// Translated from INTEGRATION__ammo.py (session 22): ammunition bins, shots, explosion sizes.
use fancy_regex::Regex;
use serde_json::Value;
use crate::fasthash::HashSet;
use std::sync::OnceLock;

use crate::battle::{Battle, UnitId};
use crate::damage_resolution::get_weapons;
use crate::equipment::{ItemId, Slot};
use crate::fire_modes::{atm_kind, is_mml, mml_kind, mml_shots};
use crate::mech_state::Mech;
use crate::pyfmt::py_strip;
use crate::weapon_profiles::is_arrow;
use crate::weapon_rules::is_torpedo;

pub const TASER_AMMO_EXPLOSION: i64 = 6;
/// A heavy flamer bin explodes for 5 per shot left (Core p.184), not for the weapon's 4 damage a shot.
pub const HEAVY_FLAMER_AMMO_EXPLOSION: i64 = 5;

pub fn narc_pod_damage(name: &str) -> Option<i64> {
    match name {
        "ISNarcBeacon" | "CLNarcBeacon" => Some(2),
        "ISImprovedNarc" => Some(3),
        _ => None,
    }
}
pub fn explosive_pod_damage(name: &str) -> Option<i64> {
    match name {
        "ISNarcBeacon" | "CLNarcBeacon" => Some(4),
        "ISImprovedNarc" => Some(6),
        _ => None,
    }
}

fn rx(cell: &'static OnceLock<Regex>, pat: &str) -> &'static Regex {
    cell.get_or_init(|| Regex::new(pat).unwrap())
}

macro_rules! re {
    ($pat:expr) => {{
        static C: OnceLock<Regex> = OnceLock::new();
        rx(&C, $pat)
    }};
}

fn norm_name(name: &str) -> String {
    name.replace([' ', '-'], "").to_uppercase()
}

fn strip_is(name: &str) -> String {
    name.strip_prefix("IS ").unwrap_or(name).to_string()
}

fn entry_of(b: &Battle, name: &str) -> Option<Value> {
    b.db.lookup_equipment(name).map(|e| e.0.clone())
}

fn cat_is(e: &Value, c: &str) -> bool {
    e.get("category").and_then(|v| v.as_str()) == Some(c)
}

/// equipment.json row of the weapon a bin feeds, found by name.
pub fn weapon_entry_for_ammo(b: &Battle, bin_name: &str) -> Option<Value> {
    let base = bin_name.split(" - ").next().unwrap();
    let base: Vec<&str> = base.split_whitespace().filter(|w| {
        let l = w.to_lowercase();
        l != "ammo" && l != "inferno"
    }).collect();
    let entry = entry_of(b, &base.join(" "))?;
    if cat_is(&entry, "weapon") { Some(entry) } else { None }
}

/// The munition a mortar bin's two-letter code names (TO:AUE pp.185-187). Only the shaped-charge round (the default) and airburst are built; the
/// other four keep their own names so a unit that carries them is told apart from one that carries shaped charge (they fire as shaped charge, loudly:
/// `stubs::stub_mortar_round`).
pub fn mortar_munition(code: &str) -> &'static str {
    match code {
        "AB" => "airburst",
        "AP" => "mortar_ap",
        "FL" => "flare",
        "SG" => "mortar_semiguided",
        "SM" => "mortar_smoke",
        _ => "standard",
    }
}

/// A mortar round TO describes but the engine does not build yet (anti-personnel, flare, semi-guided, smoke).
pub fn mortar_round_unbuilt(munition: &str) -> bool {
    matches!(munition, "mortar_ap" | "flare" | "mortar_semiguided" | "mortar_smoke")
}

fn improved_row(kind: &str, n: &str) -> String {
    match kind {
        "GAUSS" => "Improved Gauss Rifle".to_string(),
        "AC" => format!("Improved Autocannon/{}", n),
        "SRM" => format!("Improved SRM {}", n),
        _ => format!("Improved LRM {}", n),
    }
}

/// (weapon entry the bin feeds, munition, kind), or None for (None, None, None).
pub fn parse_bin(b: &Battle, bin_name: &str) -> Option<(Value, String, String)> {
    if re!(r"(?i)ArrowIV ?(Cluster|Inferno|Smoke|Thunder)").is_match(bin_name).unwrap() {
        return None;
    }
    let mut name = bin_name.to_string();
    let mut munition = "standard".to_string();
    let mut kind = String::new();
    let suffixes: [(&Regex, &str); 6] = [
        (re!(r"(?i)\s*Artemis V-capable"), "artemis5"),
        (re!(r"(?i)\s*Artemis-capable"), "artemis4"),
        (re!(r"(?i)\s*Narc-capable"), "narc"),
        (re!(r"(?i)\s*Homing(?=\s*Ammo|\s*$)"), "homing"),
        (re!(r"(?i)\s*Copperhead"), "copperhead"),
        (re!(r"(?i)\s*\(?Inferno\)?"), "inferno"),
    ];
    for (pattern, guidance) in suffixes {
        if pattern.is_match(&name).unwrap() {
            name = pattern.replace_all(&name, "").to_string();
            munition = guidance.to_string();
            break;
        }
    }
    let name_c = py_strip(&name.replace("(Clan)", "")).to_string();
    name = name_c;
    let u = norm_name(&name);
    if u.contains("NARC") && (u.contains("POD") || u.ends_with("NARC")) {
        let weapon = if u.contains("INARC") { "ISImprovedNarc" } else if u.starts_with("CL") { "CLNarcBeacon" } else { "ISNarcBeacon" };
        // iNarc specialty pods (Core pp.193-194): ECM, haywire and Nemesis pods are iNarc ammunition; one bin holds one kind
        let m = if u.contains("EXPLOSIVE") {
            "explosive"
        } else if u.contains("ECM") {
            "ecm"
        } else if u.contains("HAYWIRE") {
            "haywire"
        } else if u.contains("NEMESIS") {
            "nemesis"
        } else {
            "homing"
        };
        return entry_of(b, weapon).map(|e| (e, m.to_string(), String::new()));
    }
    if let Some(c) = re!(r"(AMMO)?(SC|AB|AP|FL|SG|SM|ARMORPIERCING)?MORTAR(AMMO)?(\d)").captures(&u).unwrap() {
        // a mortar bin names its round by a two-letter code (MegaMek / TO:AUE pp.185-187): SC shaped charge (armor-piercing, the round a mortar
        // fires when none is named, p.185), AB airburst, AP anti-personnel, FL flare, SG semi-guided, SM smoke
        let code = c.get(2)?.as_str();
        let tech = if u.starts_with("CL") || u.starts_with("CLAN") { "Clan" } else { "IS" };
        let munition = mortar_munition(code).to_string();
        return entry_of(b, &format!("{} Mech Mortar-{}", tech, &c[4])).map(|e| (e, munition, String::new()));
    }
    if let Some(c) = re!(r"^(?:CL|CLAN)IMP(?:ROVED)?(?:AMMO)?(GAUSS|AC|SRM|LRM)(\d*)(?:AMMO)?$").captures(&norm_name(&name)).unwrap() {
        return entry_of(b, &improved_row(&c[1], &c[2])).map(|e| (e, munition, String::new()));
    }
    if let Some(c) = re!(r"(?i)MML-?(\d)\s*(LRM|SRM)").captures(&name).unwrap() {
        let k = c[2].to_lowercase();
        return entry_of(b, &format!("ISMML{}", &c[1])).map(|e| (e, munition, k));
    }
    if let Some(c) = re!(r"(?i)(ATM-?\d+)\s+(ER|HE|IMP|IIW)\b").captures(&name).unwrap() {
        kind = c[2].to_lowercase();
        let first = c[1].to_string();
        let _ = first;
        name = re!(r"(?i)(ATM-?\d+)\s+(ER|HE|IMP|IIW)\b").replace_all(&name, "$1").to_string();
    }
    let own = entry_of(b, bin_name).or_else(|| entry_of(b, &name));
    let own = own.filter(|o| cat_is(o, "ammo"));
    if re!(r"(?i)\s*Cluster|\sCL(?= Ammo)").is_match(&name).unwrap()
        || own.as_ref().is_some_and(|o| o["canonical_name"].as_str().unwrap().to_uppercase().contains("CLUSTER"))
    {
        kind = "cluster".to_string();
    }
    let mut candidates = vec![name.clone()];
    if let Some(o) = &own {
        candidates.push(o["canonical_name"].as_str().unwrap().to_string());
        if let Some(al) = o.get("aliases").and_then(|a| a.as_array()) {
            candidates.extend(al.iter().map(|a| a.as_str().unwrap().to_string()));
        }
    }
    for candidate in candidates {
        let mut candidate = candidate;
        if kind == "cluster" {
            candidate = re!(r"(?i)\s*Cluster|\sCL(?= Ammo)").replace_all(&candidate, "").to_string();
        }
        candidate = py_strip(&re!(r"\((\d+|1/2 ton)\)").replace_all(&candidate, "")).to_string();
        let alts = [candidate.clone(), strip_is(&candidate), re!(r"Ammo$").replace_all(&candidate, "").to_string()];
        for c in alts {
            if let Some(entry) = weapon_entry_for_ammo(b, &c) {
                if own.as_ref().is_none_or(|o| entry.get("tech_base") == o.get("tech_base")) {
                    return Some((entry, munition, kind));
                }
            }
        }
    }
    None
}

/// Damage Value of one shot (p.107): missiles x damage each, else damage.
pub fn damage_per_shot(entry: &Value) -> Option<i64> {
    let d = entry.get("damage_per_shot").and_then(|v| v.as_i64())?;
    let rack = entry.get("rack_size").and_then(|v| v.as_i64()).unwrap_or(0);
    if entry.get("damage_type").and_then(|v| v.as_str()) == Some("Missile") && rack != 0 { Some(d * rack) } else { Some(d) }
}

pub fn is_one_shot(b: &Battle, name: &str) -> bool {
    let entry = entry_of(b, name);
    re!(r"\(I?-?OS\)|OS$|^CLI?OS").is_match(name).unwrap()
        || entry.is_some_and(|e| e.get("shots_per_ton").and_then(|v| v.as_str()) == Some("OS"))
}

/// Once per battle (fresh clone): link bins to weapons and fill them.
pub fn attach_ammo(b: &mut Battle, u: UnitId) {
    let mut seen: HashSet<ItemId> = HashSet::default();
    let slots: Vec<ItemId> = b.units[u].crits.values().flat_map(|v| v.iter()).filter_map(|s| if let Slot::Item(i) = s { Some(*i) } else { None }).collect();
    for id in slots {
        if !seen.insert(id) {
            continue; // Python walks every slot of the item: the second pass finds hasattr("feeds") true
        }
        if b.units[u].items[id].category.as_deref() != Some("ammo") || b.units[u].items[id].torpedo.is_some() {
            continue;
        }
        let name = b.units[u].items[id].name.clone();
        let parsed = parse_bin(b, &name);
        let entry = parsed.as_ref().map(|p| &p.0);
        let munition: Option<String> = parsed.as_ref().map(|p| p.1.clone());
        let kind: Option<String> = parsed.as_ref().map(|p| p.2.clone());
        let feeds = entry.map(|e| e["canonical_name"].as_str().unwrap().to_string());
        let torpedo = is_torpedo(&b.units[u], id);
        let rack = entry.and_then(|e| e.get("rack_size").and_then(|v| v.as_i64()));
        let kind_s = kind.clone().unwrap_or_default();
        let mut shots = entry.and_then(|e| e.get("shots_per_ton").and_then(|v| v.as_i64()));
        if mml_kind(&kind_s).is_some() && entry.is_some() {
            shots = mml_shots(rack, &kind_s);
        }
        let mut shots_left = shots;
        if let Some(c) = re!(r"\((\d+)\)\s*$").captures(&name).unwrap() {
            if entry.is_some() {
                shots_left = Some(c[1].parse().unwrap());
            }
        } else if re!(r" - Half\s*$").is_match(&name).unwrap() && shots_left.is_some() {
            shots_left = shots_left.map(|s| s.div_euclid(2));
        }
        let is_missile = entry.is_some_and(|e| e.get("damage_type").and_then(|v| v.as_str()) == Some("Missile"));
        let mut missiles_per_shot = if is_missile { rack.filter(|r| *r != 0).unwrap_or(1) } else { 1 };
        let mut shot_damage = entry.and_then(damage_per_shot);
        if entry.is_some_and(|e| norm_name(e["canonical_name"].as_str().unwrap()).contains("TASER")) {
            shot_damage = Some(TASER_AMMO_EXPLOSION);
        }
        if let Some(e) = entry {
            if let Some((per, ..)) = mml_kind(&kind_s) {
                shot_damage = Some(per * rack.filter(|r| *r != 0).unwrap_or(1));
            } else if let Some((per, _)) = atm_kind(&kind_s) {
                shot_damage = Some(per * rack.filter(|r| *r != 0).unwrap_or(1));
            }
            let _ = e;
        }
        if feeds.as_deref().is_some_and(|f| norm_name(f) == "HEAVYFLAMER" || norm_name(f) == "CLHEAVYFLAMER") {
            shot_damage = Some(HEAVY_FLAMER_AMMO_EXPLOSION);
        }
        let m = munition.clone().unwrap_or_default();
        if matches!(m.as_str(), "homing" | "explosive" | "ecm" | "haywire" | "nemesis" | "heat_seeking" | "ftl" | "arad" | "bola") && feeds.as_deref().is_some_and(|f| narc_pod_damage(f).is_some()) {
            let f = feeds.as_deref().unwrap();
            missiles_per_shot = 1;
            shot_damage = if m == "explosive" { explosive_pod_damage(f) } else { narc_pod_damage(f) };
        }
        // C3 Remote Sensor Launcher pods (TO:AUE p.111): the ISC3Sensors "ammo" feeds the launcher; 4 pods a ton, a slot a ton (the owner) and an explosion of 2 per unfired pod (p.111)
        let sensor_pod = norm_name(&name).contains("C3SENSORS");
        let (feeds, shots_left, shot_damage, missiles_per_shot) = if sensor_pod { (Some("ISC3RemoteSensorLauncher".to_string()), Some(crate::c3rs::PODS_PER_TON), Some(crate::c3rs::POD_EXPLOSION), 1) } else { (feeds, shots_left, shot_damage, missiles_per_shot) };
        let it = &mut b.units[u].items[id];
        it.feeds = feeds;
        it.munition = munition;
        it.kind = kind;
        it.torpedo = Some(torpedo);
        it.shots_left = shots_left;
        it.missiles_per_shot = Some(missiles_per_shot);
        it.shot_damage = Some(shot_damage);
        update_explosion(&mut b.units[u].items[id]);
    }
    for w in get_weapons(&b.units[u]) {
        let name = b.units[u].items[w].name.clone();
        let entry = entry_of(b, &name);
        let key = entry.as_ref().map(|e| e["canonical_name"].as_str().unwrap().to_string());
        let torpedo = is_torpedo(&b.units[u], w);
        let one_shot = is_one_shot(b, &name);
        let shots = entry.as_ref().and_then(|e| e.get("shots_per_ton").cloned());
        let shots_is_int = shots.as_ref().is_some_and(|v| v.is_i64() || v.is_u64());
        let mml = is_mml(b, u, w);
        let needs_ammo = !one_shot && (shots_is_int || mml || crate::c3rs::is_launcher_name(&name));
        let dt = b.units[u].items[w].damage_type.clone();
        let dps = b.units[u].items[w].damage_per_shot.unwrap_or(0);
        let arrow = is_arrow(b, u, w);
        let unknown = !one_shot
            && (shots.is_none() || shots.as_ref().is_some_and(|v| v.is_null()))
            && ((matches!(dt.as_deref(), Some("Ballistic") | Some("Missile")) && dps > 0) || arrow);
        let it = &mut b.units[u].items[w];
        it.ammo_key = key;
        it.torpedo = Some(torpedo);
        it.one_shot = Some(one_shot);
        it.fired_once = Some(false);
        it.needs_ammo = Some(needs_ammo);
        it.ammo_unknown = Some(unknown);
    }
}

/// Explosion BASE damage = shots left x damage per shot (p.95); an empty bin isn't explosive (p.180).
pub fn update_explosion(bin: &mut crate::equipment::Equipment) {
    let Some(left) = bin.shots_left else { return };
    if left <= 0 {
        bin.is_explosive = false;
        bin.explosion_damage = 0;
    } else if let Some(Some(sd)) = bin.shot_damage {
        bin.explosion_damage = left * sd;
    }
}

fn dead_ids(mech: &Mech) -> HashSet<ItemId> {
    mech.destroyed_slot_info.values().filter_map(|i| i.instance_id).collect()
}

/// Live bins holding this weapon's ammo, with shots left (unique).
pub fn bins_for(mech: &Mech, weapon: ItemId) -> Vec<ItemId> {
    let dead = dead_ids(mech);
    let w = &mech.items[weapon];
    let mut seen: HashSet<ItemId> = HashSet::default();
    let mut out = Vec::new();
    for slots in mech.crits.values() {
        for s in slots {
            let Slot::Item(id) = s else { continue };
            let it = &mech.items[*id];
            if it.category.as_deref() == Some("ammo")
                && !seen.contains(id)
                && !dead.contains(id)
                && !it.exploded
                && it.feeds.is_some()
                && it.feeds == w.ammo_key
                && it.torpedo.unwrap_or(false) == w.torpedo.unwrap_or(false)
                && it.shots_left.is_none_or(|n| n > 0)
            {
                seen.insert(*id);
                out.push(*id);
            }
        }
    }
    out
}

/// Weapons that can't fire for lack of ammo, as ItemIds (Python: a frozenset of id()).
pub fn unavailable_weapons(mech: &Mech) -> HashSet<ItemId> {
    let mut out = HashSet::default();
    let mut by_key: crate::fasthash::IndexMap<Option<String>, Vec<ItemId>> = crate::fasthash::IndexMap::default();
    for w in get_weapons(mech) {
        let it = &mech.items[w];
        if matches!(it.tsemp_recharge_until, Some(Some(_))) {
            out.insert(w);
        } else if it.one_shot.unwrap_or(false) {
            if it.fired_once.unwrap_or(false) {
                out.insert(w);
            }
        } else if it.needs_ammo.unwrap_or(false) {
            by_key.entry(it.ammo_key.clone()).or_default().push(w);
        }
    }
    for (_, ws) in by_key {
        let bins = bins_for(mech, ws[0]);
        let shots = if bins.iter().any(|b| mech.items[*b].shots_left.is_none()) {
            f64::INFINITY
        } else {
            bins.iter().map(|b| mech.items[*b].shots_left.unwrap()).sum::<i64>() as f64
        };
        let k = shots.min(ws.len() as f64) as usize;
        for w in &ws[k..] {
            out.insert(*w);
        }
    }
    out
}

/// Where a bin sits: the location whose critical slots hold it.
pub fn bin_location(mech: &Mech, bin: ItemId) -> Option<String> {
    mech.crits.iter().find(|(_, slots)| slots.iter().any(|s| matches!(s, Slot::Item(id) if *id == bin))).map(|(loc, _)| loc.clone())
}

/// The automatic bin order for a person's unit (the owner, 2026-11-21): Center Torso, side torsos, arms, legs, head; inside a
/// location the bin with the fewest shots left, the first of equals.
pub fn auto_bin(mech: &Mech, bins: &[ItemId]) -> ItemId {
    let rank = |i: ItemId| match bin_location(mech, i).as_deref() {
        Some("Center Torso") => 0,
        Some("Left Torso") | Some("Right Torso") => 1,
        Some(l) if l.ends_with("Arm") => 2,
        Some(l) if l.ends_with("Leg") => 3,
        Some("Head") => 4,
        _ => 5,
    };
    let key = |i: ItemId| (rank(i), mech.items[i].shots_left.unwrap_or(i64::MAX));
    let mut best = bins[0];
    for &i in &bins[1..] {
        if key(i) < key(best) {
            best = i;
        }
    }
    best
}

/// The bin `take` would draw the next shot of `munition` / `kind` from (the same choice, made without drawing): the person's pick if it can supply the
/// round, else the automatic order within the bins of that round; None when no bin counts shots. The weapons grid names THIS bin as the one in use (the owner,
/// 2026-12-21: with Standard / Homing / Standard / Homing bins and Standard chosen, the grid showed the Homing bin once the first Standard one was empty:
/// it named the first live bin of ANY round, not the one the shot comes out of).
pub fn bin_to_draw(b: &Battle, u: UnitId, weapon: ItemId, munition: Option<&str>, kind: Option<&str>) -> Option<ItemId> {
    let mut bins = bins_for(&b.units[u], weapon);
    if let Some(k) = kind {
        bins.retain(|i| b.units[u].items[*i].kind.as_deref().unwrap_or("") == k);
    }
    let mun_of = |i: ItemId| b.units[u].items[i].munition.clone().unwrap_or_else(|| "standard".into());
    let preferred: Vec<ItemId> = bins.iter().copied().filter(|i| Some(mun_of(*i).as_str()) == munition).collect();
    if !preferred.is_empty() {
        bins = preferred;
    }
    let counted: Vec<ItemId> = bins.iter().copied().filter(|i| b.units[u].items[*i].shots_left.is_some()).collect();
    if counted.is_empty() {
        return None;
    }
    let pname = b.units[u].side_name.clone().unwrap_or_default();
    if b.player.is_player(&pname) {
        let forced = b.player.unit(&pname).and_then(|c| c.bin.get(&weapon)).copied().filter(|i| counted.contains(i));
        return Some(forced.unwrap_or_else(|| auto_bin(&b.units[u], &counted)));
    }
    let mut best = counted[0];
    for &i in &counted[1..] {
        if b.units[u].items[i].shots_left < b.units[u].items[best].shots_left {
            best = i;
        }
    }
    Some(best)
}

/// spend() that also returns the munition actually fired: (note, munition).
pub fn take(b: &mut Battle, u: UnitId, weapon: ItemId, munition: Option<&str>, kind: Option<&str>) -> (String, String) {
    if let Some(note) = crate::infantry::spend_tool(&mut b.units[u], weapon) {
        return (note, "standard".into());
    }
    if b.units[u].items[weapon].one_shot.unwrap_or(false) {
        b.units[u].items[weapon].fired_once = Some(true);
        // the single shot is whatever munition the unit's setup loaded (Core p.182)
        let m = b.units[u].items[weapon].munition.clone().unwrap_or_else(|| "standard".into());
        return ("one-shot: now spent".into(), m);
    }
    if b.units[u].items[weapon].ammo_unknown.unwrap_or(false) {
        let side = b.units[u].side_name.clone().unwrap_or_default();
        let wname = b.units[u].items[weapon].name.clone();
        crate::stubs::stub_ammo_data(b, &side, &wname);
        return (String::new(), "standard".into());
    }
    if !b.units[u].items[weapon].needs_ammo.unwrap_or(false) {
        return (String::new(), "standard".into());
    }
    let mut bins = bins_for(&b.units[u], weapon);
    if let Some(k) = kind {
        bins.retain(|i| b.units[u].items[*i].kind.as_deref().unwrap_or("") == k);
    }
    if bins.is_empty() {
        return ("no ammo".into(), munition.unwrap_or("standard").to_string());
    }
    let mun_of = |b: &Battle, i: ItemId| b.units[u].items[i].munition.clone().unwrap_or_else(|| "standard".into());
    let preferred: Vec<ItemId> = bins.iter().copied().filter(|i| Some(mun_of(b, *i).as_str()) == munition).collect();
    if !preferred.is_empty() {
        bins = preferred;
    }
    let counted: Vec<ItemId> = bins.iter().copied().filter(|i| b.units[u].items[*i].shots_left.is_some()).collect();
    if counted.is_empty() {
        return (String::new(), mun_of(b, bins[0]));
    }
    let pname = b.units[u].side_name.clone().unwrap_or_default();
    let mut best = counted[0];
    if b.player.is_player(&pname) {
        // a unit a person controls: the bin the person picked, else the automatic order (the owner, 2026-11-21)
        let forced = b.player.unit(&pname).and_then(|c| c.bin.get(&weapon)).copied().filter(|i| counted.contains(i));
        best = forced.unwrap_or_else(|| auto_bin(&b.units[u], &counted));
    } else {
        for &i in &counted[1..] {
            if b.units[u].items[i].shots_left < b.units[u].items[best].shots_left {
                best = i; // min(): the first of equals
            }
        }
    }
    let it = &mut b.units[u].items[best];
    it.shots_left = it.shots_left.map(|n| n - 1);
    update_explosion(it);
    let note = format!("{}: {} shots left", crate::mech_state::loaded_name(it), it.shots_left.unwrap());
    let emptied = it.shots_left == Some(0);
    let round = mun_of(b, best);
    // A PICKED BIN THAT RUNS EMPTY HANDS ITS PICK ON (the owner, 2026-12-20: "If the bin runs out of ammo, switch to the next bin of the same type if
    // possible, otherwise the first bin of the next type"): every weapon of this unit that had picked it now has the next bin picked
    if emptied && b.player.is_player(&pname) {
        let was: Vec<ItemId> = b.player.unit_mut(&pname).bin.iter().filter(|(_, v)| **v == best).map(|(k, _)| *k).collect();
        for w in was {
            match next_bin_after(b, u, w, best) {
                Some(n) => { b.player.unit_mut(&pname).bin.insert(w, n); }
                None => { b.player.unit_mut(&pname).bin.remove(&w); }
            }
        }
    }
    (note, round)
}

/// The bin that follows `empty` for `weapon` once `empty` has run dry: the first live bin of the SAME kind of round (munition and ammo kind), else the first
/// live bin of the next kind, in the order the bins stand in the 'Mech (`bins_for`); none when no bin is left.
pub fn next_bin_after(b: &Battle, u: UnitId, weapon: ItemId, empty: ItemId) -> Option<ItemId> {
    let m = &b.units[u];
    let key = |i: ItemId| (m.items[i].munition.clone().unwrap_or_else(|| "standard".into()), m.items[i].kind.clone().unwrap_or_default());
    let live: Vec<ItemId> = bins_for(m, weapon).into_iter().filter(|&i| i != empty).collect();
    let k = key(empty);
    live.iter().copied().find(|&i| key(i) == k).or_else(|| live.first().copied())
}

pub fn spend(b: &mut Battle, u: UnitId, weapon: ItemId, munition: Option<&str>, kind: Option<&str>) -> String {
    take(b, u, weapon, munition, kind).0
}

/// 2 heat per missile left in an exploding inferno bin, max 30 (p.192).
pub fn inferno_heat(bin: &crate::equipment::Equipment) -> i64 {
    match bin.shots_left {
        None => 30,
        Some(n) => 30.min(2 * n * bin.missiles_per_shot.unwrap_or(1)),
    }
}

/// NARC HOMING AMMO FOR THE FORCE (the owner's rule, 2026-11-20; setting NARC_HOMING_FOR_FORCE, Rust engine only): "if a team has Narc or
/// iNarc with homing beacon ammo on its side, all standard LRM and SRM ammo in their force is replaced with Narc homing ammo. Ammo
/// choice can be changed later." Narc-capable missiles get the beacon's bonus (Core pp.188, 193; `electronics::guidance`). Only bins of
/// standard ammunition for a standard LRM or SRM launcher (Inner Sphere or Clan; not Streak, Extended, Enhanced, Improved, MML, ATM,
/// Artemis or inferno) change; their shots and explosion stay the same. A setting absent from a scenario (the Python's units and
/// every reference battle) is off: the rules-as-written bins, as the unit file says. Runs once, when the battle starts. Returns the
/// number of bins changed.
pub fn narc_homing_for_force(b: &mut Battle) -> usize {
    if !(b.cfg.has("NARC_HOMING_FOR_FORCE") && b.cfg.b("NARC_HOMING_FOR_FORCE")) {
        return 0;
    }
    let side = |m: &Mech| m.team.clone().or_else(|| m.side_name.clone()).unwrap_or_default();
    let is_homing_bin = |e: &crate::equipment::Equipment| {
        e.category.as_deref() == Some("ammo") && e.munition.as_deref() == Some("homing") && e.feeds.as_deref().is_some_and(|f| narc_pod_damage(f).is_some())
    };
    let teams: HashSet<String> = b.units.iter().filter(|m| m.items.iter().any(&is_homing_bin)).map(&side).collect();
    let standard = re!(r"^(CL)?(LRM|SRM) ?\d+$");
    let mut changed = 0;
    for u in 0..b.units.len() {
        if !teams.contains(&side(&b.units[u])) {
            continue;
        }
        let name = b.units[u].side_name.clone().unwrap_or_default();
        let mut loaded: Vec<String> = Vec::new();
        for e in b.units[u].items.iter_mut() {
            let launcher = e.feeds.as_deref().is_some_and(|f| standard.is_match(f).unwrap());
            if e.category.as_deref() == Some("ammo") && e.munition.as_deref() == Some("standard") && launcher && !e.munition_chosen.unwrap_or(false) {
                e.munition = Some("narc".to_string());
                loaded.push(e.name.clone());
            }
        }
        changed += loaded.len();
        for bin in loaded {
            b.log.log(format!("  {}: {} loaded with Narc homing missiles (the force carries homing beacons)", name, bin));
        }
    }
    changed
}

/// The ammunition a bin may be loaded with in a unit's setup (backlog N5, "Ammo choice can be changed later"): always the
/// standard round; for a standard LRM / SRM launcher (the Narc force rule's list) Narc-capable missiles (Core p.193); for an
/// SRM launcher inferno rounds (p.192); for an Arrow IV homing rounds (p.193, with TAG). More kinds come with N10 (special
/// munitions). The bin's own kind (an Artemis-capable bin, a Narc pod, MML / ATM rounds...) stays as the unit file says.
pub fn bin_choices(b: &Battle, u: UnitId, id: ItemId) -> Vec<&'static str> {
    let e = &b.units[u].items[id];
    // ONE-SHOT LAUNCHERS (Core p.182): "the single shot carried by an OS launcher can be of any munition type available to that
    // launcher type", so a one-shot weapon is its own bin and takes its base launcher's rounds
    if e.one_shot == Some(true) && e.category.as_deref() != Some("ammo") {
        return e.ammo_key.as_deref().map(|k| feed_choices(&one_shot_base(k))).unwrap_or_default();
    }
    if e.category.as_deref() != Some("ammo") {
        return Vec::new();
    }
    let Some(feeds) = e.feeds.as_deref() else { return Vec::new() };
    let base = e.munition.as_deref().unwrap_or("standard");
    // ADVANCED TACTICAL MISSILES (Core p.186): standard, extended-range and high-explosive rounds, one kind to a bin; every kind holds
    // the same shots a ton (p.252), so a bin may be loaded with any of them. The improved ATM adds IMP and IIW rounds (MegaMek; the
    // rulebooks in the library do not cover the iATM).
    if re!(r"^CLATM\d+$").is_match(feeds).unwrap() {
        return vec!["standard", "er", "he"];
    }
    if re!(r"(?i)^CLIATM\d+$").is_match(feeds).unwrap() {
        return vec!["standard", "er", "he", "imp", "iiw"];
    }
    // MULTI-MISSILE LAUNCHERS (Core p.190-193, TO:AUE pp.180-184): an MML bin is an LRM bin or an SRM bin (its kind), and takes the rounds of
    // that launcher (the owner, 2026-12-13: "MML rounds are the same as SRM and LRM rounds. Just need to connect the right wiring")
    if re!(r"^ISMML\d$").is_match(feeds).unwrap() && matches!(base, "standard" | "narc") {
        return match e.kind.as_deref() {
            Some("lrm") => vec!["standard", "narc", "semiguided", "heat_seeking", "arad", "ftl", "magnetic_pulse", "incendiary", "mine_clearance", "swarm", "swarm_i"],
            Some("srm") => vec!["standard", "narc", "inferno", "ax", "heat_seeking", "arad", "magnetic_pulse", "mine_clearance", "tandem"],
            _ => Vec::new(),
        };
    }
    if !matches!(base, "standard" | "narc" | "inferno" | "homing" | "ap" | "precision" | "caseless" | "semiguided" | "ax" | "flak" | "smoke" | "inferno_iv" | "thunder" | "explosive" | "ecm" | "haywire" | "nemesis" | "tandem" | "swarm" | "swarm_i" | "magnetic_pulse" | "incendiary" | "mine_clearance" | "bola" | "airburst" | "copperhead") || e.kind.as_deref().is_some_and(|k| !k.is_empty()) {
        return Vec::new();
    }
    feed_choices(feeds)
}

/// Is `feeds` an ATM or improved ATM launcher? Its bins' choice is the round's kind (`atm_kind`), not its munition.
pub fn is_atm_feed(feeds: &str) -> bool {
    re!(r"(?i)^CLI?ATM\d+$").is_match(feeds).unwrap()
}

/// A one-shot launcher's base launcher, spelled as a bin's `feeds` names it: "ISSRM2OS" -> "SRM2", "LRM 5 (OS)" -> "LRM 5",
/// "ISNarcBeacon (OS)" -> "ISNarcBeacon".
pub fn one_shot_base(key: &str) -> String {
    let k = re!(r"\s*\((I-?)?OS\)$|I?OS$").replace(key, "").to_string();
    if re!(r"^IS(SRM|LRM)").is_match(&k).unwrap() { k[2..].to_string() } else { k }
}

/// What a bin (or a one-shot weapon) is loaded with now, as the Configure unit window shows it: an ATM bin's kind ("standard",
/// "er", "he", "imp", "iiw"), else its munition; a one-shot weapon the setup has not changed carries its launcher's first round.
pub fn bin_current(b: &Battle, u: UnitId, id: ItemId) -> String {
    let e = &b.units[u].items[id];
    if e.feeds.as_deref().is_some_and(is_atm_feed) {
        return e.kind.clone().filter(|k| !k.is_empty()).unwrap_or_else(|| "standard".into());
    }
    if e.one_shot == Some(true) && e.category.as_deref() != Some("ammo") && e.munition.is_none() {
        return bin_choices(b, u, id).first().copied().unwrap_or("standard").to_string();
    }
    e.munition.clone().unwrap_or_else(|| "standard".into())
}

/// The rounds a launcher (a bin's `feeds`) may load beyond its own fixed kind.
fn feed_choices(feeds: &str) -> Vec<&'static str> {
    // 'MECH MORTARS (TO:AUE pp.185-187): shaped charge (armor-piercing, the default) or airburst. The other four rounds are not built.
    if re!(r"^(IS|Clan) Mech Mortar-\d$").is_match(feeds).unwrap() {
        return vec!["standard", "airburst"];
    }
    // COPPERHEAD (TO:AUE p.167): a Sniper or Thumper artillery piece (not its cannon) may load shells that home on a TAG-designated target
    if re!(r"^IS(Sniper|Thumper)$").is_match(feeds).unwrap() {
        return vec!["standard", "copperhead"];
    }
    if narc_pod_damage(feeds).is_some() {
        // NARC / INARC PODS (Core pp.193-194): a Narc beacon carries homing or explosive pods; an iNarc also ECM, haywire and Nemesis pods
        return if feeds == "ISImprovedNarc" { vec!["homing", "explosive", "ecm", "haywire", "nemesis"] } else if feeds == "ISNarcBeacon" { vec!["homing", "explosive", "bola"] } else { vec!["homing", "explosive"] };
    }
    if re!(r"^(CL)?LRM ?\d+$").is_match(feeds).unwrap() {
        // semi-guided LRMs are Inner Sphere (Core p.193)
        let mut v = if feeds.starts_with("CL") { vec!["standard", "narc"] } else { vec!["standard", "narc", "semiguided"] };
        // Tactical Operations missile rounds (TO:AUE pp.180-181; the owner, 2026-12-10): heat-seeking, anti-radiation and, for LRMs, follow-the-leader
        v.extend(["heat_seeking", "arad", "ftl", "magnetic_pulse", "incendiary", "mine_clearance", "swarm"]);
        if !feeds.starts_with("CL") {
            v.push("swarm_i");
        }
        // thunder LRMs lay minefields; a launcher under class 10 cannot (Core p.193)
        if feeds.trim_start_matches("CL").trim_start_matches("LRM").trim().parse::<i64>().is_ok_and(|n| n >= 10) {
            v.push("thunder");
        }
        return v;
    }
    if re!(r"^(CL)?SRM ?\d+$").is_match(feeds).unwrap() {
        // acid (AX) missiles are Inner Sphere SRM rounds (Core p.192)
        return if feeds.starts_with("CL") { vec!["standard", "narc", "inferno", "heat_seeking", "arad", "magnetic_pulse", "mine_clearance"] } else { vec!["standard", "narc", "inferno", "ax", "heat_seeking", "arad", "magnetic_pulse", "mine_clearance", "tandem"] };
    }
    if re!(r"(?i)ARROWIV").is_match(feeds).unwrap() {
        // smoke, inferno and thunder Arrow IV rounds (Core pp.190-191)
        return vec!["standard", "homing", "smoke", "inferno_iv", "thunder"];
    }
    // AUTOCANNON MUNITIONS (Core pp.191-192; backlog N10): armor-piercing and precision for a standard or light AC, caseless for
    // those and the rotary AC (flak and cluster only matter against airborne units / are the LB-X's own)
    if re!(r"^(Autocannon|Light Auto Cannon)/\d+$").is_match(feeds).unwrap() {
        return vec!["standard", "ap", "precision", "caseless", "flak"];
    }
    if re!(r"RotaryAC\d+$").is_match(feeds).unwrap() {
        return vec!["standard", "caseless"];
    }
    Vec::new()
}

/// Core p.190 "Ammunition Multiplier": the shots a ton of this munition holds, as a share of standard rounds.
pub fn munition_multiplier(munition: &str) -> f64 {
    match munition {
        "ap" => 0.8,
        "precision" => 0.6,
        "caseless" => 2.0,
        _ => 1.0,
    }
}

/// A unit's setup chose a half load for this bin (FORCES "ammo" key "<loc>:<slot>:half"; Core p.37 "Ammo Bin Loads"): the rounds are
/// halved, rounded down. Applied BEFORE a special munition's multiplier, which the book applies only after the half load.
pub fn halve_bin(b: &mut Battle, u: UnitId, location: &str, slot: usize) {
    let name = b.units[u].side_name.clone().unwrap_or_default();
    let Some(Slot::Item(id)) = b.units[u].crits.get(location).and_then(|v| v.get(slot)).cloned() else {
        b.log(format!("  {}: half load for {} slot {} ignored - no bin there.", name, location, slot + 1));
        return;
    };
    let e = &mut b.units[u].items[id];
    let Some(s) = e.shots_left.filter(|_| e.category.as_deref() == Some("ammo")) else { return };
    e.shots_left = Some(s.div_euclid(2));
    update_explosion(e);
    let bin = e.name.clone();
    b.log(format!("  {}: {} carries a half load (chosen in the unit's setup).", name, bin));
}

/// A unit's setup chose this bin's ammunition (FORCES "ammo"): the bin at `location`, `slot` (any slot of it) is loaded
/// with `munition` if `bin_choices` allows it; anything else is a log line, not a silent default.
pub fn choose_bin_munition(b: &mut Battle, u: UnitId, location: &str, slot: usize, munition: &str) {
    let name = b.units[u].side_name.clone().unwrap_or_default();
    let id = match b.units[u].crits.get(location).and_then(|v| v.get(slot)) {
        Some(Slot::Item(id)) => *id,
        _ => {
            b.log(format!("  {}: ammunition choice for {} slot {} ignored - no bin there.", name, location, slot + 1));
            return;
        }
    };
    // a mine dispenser's kind of mine, for both its shots (TO:AUE p.137)
    if crate::mine_dispenser::is_dispenser(b, u, id) {
        if crate::mine_dispenser::MINE_KINDS.contains(&munition) {
            b.units[u].items[id].munition = Some(munition.to_string());
            b.log(format!("  {}: a mine dispenser loaded with {} mines (chosen in the unit's setup).", name, crate::mine_dispenser::words(munition)));
        }
        return;
    }
    if bin_current(b, u, id) == munition {
        return; // already loaded so: nothing changes
    }
    if !bin_choices(b, u, id).contains(&munition) {
        let bin = b.units[u].items[id].name.clone();
        b.log(format!("  {}: ammunition choice '{}' for {} ignored - not a choice for that bin.", name, munition, bin));
        return;
    }
    // a one-shot weapon's single shot (Core p.182): the round it fires; it holds no bin to resize
    if b.units[u].items[id].category.as_deref() != Some("ammo") {
        let e = &mut b.units[u].items[id];
        e.munition = Some(munition.to_string());
        e.munition_chosen = Some(true);
        let w = e.name.clone();
        b.log(format!("  {}: {} loaded with {} rounds (chosen in the unit's setup).", name, w, munition));
        return;
    }
    // an ATM bin (Core p.186): the kind changes, and with it the damage a missile does and so the bin's explosion; the shots stay (p.252)
    if b.units[u].items[id].feeds.as_deref().is_some_and(is_atm_feed) {
        let e = &mut b.units[u].items[id];
        let k = if munition == "standard" { String::new() } else { munition.to_string() };
        let old = e.name.clone();
        let plain = re!(r"(?i)(ATM-?\d+)\s+(ER|HE|IMP|IIW)\b").replace_all(&old, "$1").to_string();
        e.name = if k.is_empty() {
            plain
        } else {
            re!(r"(?i)(ATM-?\d+)").replace(&plain, format!("$1 {}", k.to_uppercase()).as_str()).to_string()
        };
        if let Some((per, _)) = atm_kind(munition) {
            e.shot_damage = Some(Some(per * e.missiles_per_shot.unwrap_or(1)));
        }
        e.kind = Some(k);
        e.munition_chosen = Some(true);
        update_explosion(&mut b.units[u].items[id]);
        let bin = b.units[u].items[id].name.clone();
        b.log(format!("  {}: {} (was {}) chosen in the unit's setup.", name, bin, old));
        return;
    }
    let e = &mut b.units[u].items[id];
    // a bin switched to a munition with another Ammunition Multiplier holds that many shots (rounded down; p.190)
    let before = munition_multiplier(e.munition.as_deref().unwrap_or("standard"));
    if let Some(s) = e.shots_left {
        e.shots_left = Some((s as f64 / before * munition_multiplier(munition)).floor() as i64);
    }
    e.munition = Some(munition.to_string());
    e.munition_chosen = Some(true);
    // tandem-charge warheads explode for 3 a missile (TO:AUE p.184)
    if munition == "tandem" {
        if let Some(mps) = e.missiles_per_shot {
            e.shot_damage = Some(Some(3 * mps));
        }
    }
    // a pod bin's damage: explosive pods hit for 4 (6 for an iNarc); any other pod blows up for 2 (3) when its bin is hit
    if let Some(f) = e.feeds.clone() {
        if narc_pod_damage(&f).is_some() {
            e.shot_damage = Some(if munition == "explosive" { explosive_pod_damage(&f) } else { narc_pod_damage(&f) });
        }
    }
    update_explosion(&mut b.units[u].items[id]);
    let e = &mut b.units[u].items[id];
    let bin = e.name.clone();
    b.log(format!("  {}: {} loaded with {} rounds (chosen in the unit's setup).", name, bin, munition));
}
