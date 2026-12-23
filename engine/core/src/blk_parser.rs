//! Reads MegaMek's `.blk` vehicle files (spec G4). A block is `<tag>`, one value a line, `</tag>`. Structure is not in the file: a tenth of the
//! tonnage, rounded up, in every location (TM pp.98-99). A file that holds something the engine does not model is REFUSED with the reason
//! (`Err`), never loaded with a hole in it; what has no effect in play on today's maps is loaded and named in the notes (`NO_EFFECT`).
//!
//! The vehicle's equipment sits in `Mech::crits` under its locations ("Front", "Right", "Left", "Rear", "Turret", "Front Turret") and "Body",
//! ONE slot an item. "Body" is in `crits` only: nothing can hit it, so it is not in `locations`.

use std::collections::BTreeSet;

use crate::equipment::{EquipmentDb, Slot};
use crate::fasthash::IndexMap;
use crate::mech_state::{ArmorType, Location, Mech, StructureType};
use crate::pyfmt::Num;
use crate::unit_kind::{KindData, Motive, TurretState, VehicleData};

/// Tonnage above which the vehicle is a large one (`VehicleData::large`; TW p.206, TO:AUE p.190).
fn largest_tons(motive: Motive) -> i64 {
    match motive {
        Motive::Tracked => 100,
        Motive::Wheeled => 80,
        Motive::Hover => 50,
        Motive::Vtol => 30,
        Motive::Wige => 80,
        Motive::Naval | Motive::Submarine => 300,
        Motive::Hydrofoil => 100,
    }
}

/// The sides of a large ground vehicle, in the file's order.
const HULL_OF_SIX: [&str; 6] = ["Front", "Front Right", "Front Left", "Rear Right", "Rear Left", "Rear"];

/// Equipment with nothing to do in a battle on today's maps: loaded, listed in the notes, no slot kept. Letters and digits only, lower case, no tech
/// prefix. (Drone controls: no drones here. Mobile field base: repairs between battles. Ultra-light chassis: construction only.)
const NO_EFFECT: [&str; 20] = [
    "dumperfront", "dumperrear", "dumperleft", "dumperright",
    "hydrofoilchassismod", "submersiblechassismod",
    "highresimager", "infraredimager", "lookdownradar",
    "convertiblechassismod",
    "svchassismodtractor", "svchassismodtrailer", "hitch", "combatvehicleescapepod",
    "manipulatornonmechnonbattlearmor", "manipulator", "dronecarriercontrolsystem", "mobilefieldbase", "ultralightchassismod", "ultralightchassis",
];

/// One `<tag>` block's lines, trimmed, blank ones dropped. None when the file has no such block.
pub(crate) fn block(text: &str, tag: &str) -> Option<Vec<String>> {
    let (open, close) = (format!("<{}>", tag).to_lowercase(), format!("</{}>", tag).to_lowercase());
    let mut out: Option<Vec<String>> = None;
    for line in text.lines() {
        let line = line.trim();
        match &mut out {
            None => {
                if line.to_lowercase() == open {
                    out = Some(Vec::new());
                }
            }
            Some(v) => {
                if line.to_lowercase() == close {
                    return out;
                }
                if !line.is_empty() && !line.starts_with('#') {
                    v.push(line.to_string());
                }
            }
        }
    }
    None
}

pub(crate) fn first(text: &str, tag: &str) -> Option<String> {
    block(text, tag)?.into_iter().next()
}

pub(crate) fn number(text: &str, tag: &str) -> Result<Option<f64>, String> {
    match first(text, tag) {
        None => Ok(None),
        Some(s) => s.parse::<f64>().map(Some).map_err(|_| format!("<{}> is not a number: {:?}", tag, s)),
    }
}

/// The engine codes of the file: the words the rest of the engine looks for in `Mech::engine_desc`.
fn engine_name(code: i64) -> Result<&'static str, String> {
    Ok(match code {
        0 => "Fusion Engine",
        1 => "ICE Engine",
        2 => "XL Engine",
        3 => "XXL Engine",
        4 => "Light Engine",
        5 => "Compact Engine",
        6 => "Fuel Cell Engine",
        7 => "Fission Engine",
        8 => "None",
        9 => "Maglev Engine",
        10 => "Steam Engine",
        11 => "Battery Engine",
        12 => "Solar Engine",
        13 => "External Engine",
        n => return Err(format!("unknown engine type {}", n)),
    })
}

/// The armor codes: (what it does in play, its name, its Barrier Armor Rating).
fn armor_of(code: i64) -> Result<(ArmorType, &'static str, Option<i64>), String> {
    Ok(match code {
        0 => (ArmorType::Standard, "Standard", None),
        1 => (ArmorType::Standard, "Ferro-Fibrous", None),
        2 => (ArmorType::Reactive, "Reactive", None),
        3 => (ArmorType::Reflective, "Reflective", None),
        4 => (ArmorType::Hardened, "Hardened", None),
        5 => (ArmorType::Standard, "Light Ferro-Fibrous", None),
        6 => (ArmorType::Standard, "Heavy Ferro-Fibrous", None),
        16 => (ArmorType::FerroLamellor, "Ferro-Lamellor", None),
        22 => (ArmorType::Standard, "Vehicular Stealth", None),
        26 => (ArmorType::BallisticReinforced, "Ballistic-Reinforced", None),
        43..=51 => (ArmorType::Standard, "Support", Some(code - 41)),
        7 => return Err("patchwork armor is not modelled on vehicles".into()),
        n => return Err(format!("unknown armor type {}", n)),
    })
}

/// An equipment line without its marks.
struct Line {
    name: String,
    sponson: bool,
    size: Option<f64>,
    shots: Option<i64>,
}

/// Takes the marks off in MegaMek's order: size, shots, OMNI, pintle, sponson, facing (its BLKFile.loadEquipment).
fn read_line(raw: &str) -> Result<Line, String> {
    let mut name = raw.trim().to_string();
    let find = |name: &str, mark: &str| name.to_uppercase().find(mark);
    let mut size = None;
    if let Some(i) = find(&name, ":SIZE:") {
        size = Some(name[i + 6..].trim().trim_end_matches(":OMNI").parse::<f64>().map_err(|_| format!("cannot read the size in {:?}", raw))?);
        name.truncate(i);
    }
    let mut shots = None;
    if let Some(i) = find(&name, ":SHOTS") {
        let rest = &name[i + 6..];
        let end = rest.find('#').ok_or_else(|| format!("cannot read the shots in {:?}", raw))?;
        shots = Some(rest[..end].trim().parse::<i64>().map_err(|_| format!("cannot read the shots in {:?}", raw))?);
        name.truncate(i);
    }
    let mut sponson = false;
    for (mark, is_sponson) in [(":OMNI", false), ("(PT)", true), ("(ST)", true), ("(F)", false), ("(FL)", false), ("(FR)", false), ("(RL)", false), ("(RR)", false), ("(R)", false)] {
        if name.to_uppercase().ends_with(mark) {
            name.truncate(name.len() - mark.len());
            name = name.trim().to_string();
            sponson |= is_sponson;
        }
    }
    Ok(Line { name, sponson, size, shots })
}

/// Basic / advanced fire control on a support vehicle (TW p.206): the to-hit modifier it leaves.
fn fire_control_of(key: &str) -> Option<i64> {
    match key {
        "advancedfirecontrol" => Some(0),
        "basicfirecontrol" => Some(1),
        _ => None,
    }
}

pub fn parse_blk(db: &EquipmentDb, text: &str, out: &mut String) -> Result<Mech, String> {
    let unit_type = first(text, "UnitType").ok_or("no <UnitType> in the file")?;
    let support = match unit_type.as_str() {
        // (MegaMek reads the older words for a tank and a ProtoMech too, MekFileParser.java: other programs' files may still say them)
        "Tank" | "VTOL" | "Naval" | "Surface" | "Hydrofoil" => false,
        "SupportTank" | "SupportVTOL" | "LargeSupportTank" => true,
        "Infantry" => return crate::infantry::parse_platoon(db, text, out),
        "BattleArmor" => return crate::infantry::parse_suits(text, out),
        "ProtoMek" | "ProtoMech" => return crate::proto::parse(db, text, out),
        other => return Err(format!("units of type {} are not modelled yet", other)),
    };
    let motion = first(text, "motion_type").ok_or("no <motion_type> in the file")?;
    let motive = Motive::from_name(&motion).ok_or_else(|| format!("{} vehicles are not modelled yet", motion))?;
    let tons = number(text, "tonnage")?.ok_or("no <tonnage> in the file")?;
    let mass = tons.ceil() as i64;
    let large = mass > largest_tons(motive);
    let six_sided = large && !motive.rotor();
    let cruise = number(text, "cruiseMP")?.ok_or("no <cruiseMP> in the file")? as i64;

    let armor: Vec<i64> = block(text, "armor").ok_or("no <armor> in the file")?.iter().map(|s| s.parse::<i64>().map_err(|_| format!("<armor> holds {:?}", s))).collect::<Result<_, _>>()?;
    // the file's order: Front, Right, Left, Rear, then the turret; with two turrets the main (rear) one first
    // (a VTOL's rotor comes before its turret)
    let names: &[&str] = match armor.len() {
        5 if motive.rotor() => &["Front", "Right", "Left", "Rear", "Rotor"],
        6 if motive.rotor() => &["Front", "Right", "Left", "Rear", "Rotor", "Turret"],
        6 if six_sided => &HULL_OF_SIX,
        7 if six_sided => &["Front", "Front Right", "Front Left", "Rear Right", "Rear Left", "Rear", "Turret"],
        8 if six_sided => &["Front", "Front Right", "Front Left", "Rear Right", "Rear Left", "Rear", "Turret", "Front Turret"],
        n if six_sided => return Err(format!("<armor> has {} numbers, not 6 to 8", n)),
        4 => &["Front", "Right", "Left", "Rear"],
        5 => &["Front", "Right", "Left", "Rear", "Turret"],
        6 => &["Front", "Right", "Left", "Rear", "Turret", "Front Turret"],
        n => return Err(format!("<armor> has {} numbers, not {}", n, "4 to 6")),
    };
    let (armor_type, armor_name, armor_barrier) = armor_of(number(text, "armor_type")?.unwrap_or(0.0) as i64)?;
    let barrier = number(text, "barrating")?.map(|n| n as i64).or(armor_barrier);
    let structure = (tons / 10.0).ceil() as i64;

    let mut mech = Mech::new("biped");
    mech.chassis = first(text, "Name").ok_or("no <Name> in the file")?;
    mech.model = first(text, "Model").unwrap_or_default();
    mech.mass = Some(mass);
    mech.engine_desc = Some(engine_name(number(text, "engine_type")?.unwrap_or(0.0) as i64)?.to_string());
    mech.armor_desc = Some(armor_name.to_string());
    mech.structure_desc = Some("Standard".to_string());
    mech.structure_type = StructureType::Standard;
    mech.is_industrial = Some(false);
    let tech = first(text, "type").unwrap_or_default();
    mech.tech_base = Some(tech.clone());
    mech.cockpit_type = Some(String::new());
    mech.gyro_type = Some(String::new());
    mech.base_walk_mp = cruise;
    mech.base_jump_mp = 0;
    mech.base_heat_sinks = 0;

    // the 'Mech body goes: no legs, limbs, torsos or sensors in a head
    mech.items.clear();
    mech.crits = IndexMap::default();
    mech.leg_locations = Vec::new();
    mech.limb_locations = Vec::new();
    mech.side_torso_child = IndexMap::default();
    mech.destroyed_leg_actuators = IndexMap::default();
    mech.initial_sensor_slots = 0;
    mech.locations = names.iter().zip(&armor).map(|(l, a)| (l.to_string(), Location { armor: Num::I(*a), rear_armor: None, structure: Num::I(structure), destroyed: false })).collect();
    mech.max_armor = names.iter().zip(&armor).map(|(l, a)| (l.to_string(), *a)).collect();
    mech.max_rear_armor = IndexMap::default();
    mech.max_structure = names.iter().map(|l| (l.to_string(), structure)).collect();
    mech.armor_type = names.iter().map(|l| (l.to_string(), armor_type)).collect();

    let mut data = VehicleData::new(motive, cruise);
    data.support = support;
    data.large = large;
    data.barrier = barrier;
    data.fire_control = if support { 2 } else { 0 };
    data.omni = first(text, "omni").is_some_and(|v| v != "0");
    data.tons = tons;
    data.trailer = first(text, "trailer").is_some_and(|v| v != "0");
    for line in block(text, "transporters").unwrap_or_default() {
        let mut parts = line.split(':');
        if parts.next().is_some_and(|k| k.eq_ignore_ascii_case("troopspace")) {
            data.troop_space += parts.next().and_then(|n| n.trim().parse::<f64>().ok()).unwrap_or(0.0);
        }
    }
    let sides = if six_sided { 6 } else { 4 };
    for l in names.iter().skip(sides).filter(|l| **l != "Rotor") {
        data.turrets.push(TurretState { location: l.to_string(), pointing: 0, jammed: false, has_jammed: false, locked: false });
    }

    let clan = tech.starts_with("Clan") || tech.contains("(Clan");
    let mut special: BTreeSet<(String, Option<String>)> = BTreeSet::new();
    let mut off_road = false;
    let mut idle: Vec<String> = Vec::new();
    let mut unknown: Vec<String> = Vec::new();
    let mut places: Vec<(&str, &str)> = vec![("Front Equipment", "Front"), ("Right Equipment", "Right"), ("Left Equipment", "Left"), ("Rear Equipment", "Rear")];
    if six_sided {
        places = vec![
            ("Front Equipment", "Front"), ("Front Right Equipment", "Front Right"), ("Front Left Equipment", "Front Left"),
            ("Rear Right Equipment", "Rear Right"), ("Rear Left Equipment", "Rear Left"), ("Rear Equipment", "Rear"),
        ];
    }
    match names.len() - sides + 4 {
        n if motive.rotor() => {
            places.push(("Rotor Equipment", "Rotor"));
            if n == 6 {
                places.push(("Turret Equipment", "Turret"));
            }
        }
        5 => places.push(("Turret Equipment", "Turret")),
        6 => places.extend([("Rear Turret Equipment", "Turret"), ("Front Turret Equipment", "Front Turret")]),
        _ => {}
    }
    places.push(("Body Equipment", "Body"));
    if names.len() == sides && block(text, "Turret Equipment").is_some_and(|v| !v.is_empty()) {
        return Err("it has turret equipment but no turret armor".into());
    }
    for (tag, location) in places {
        let mut slots: Vec<Slot> = Vec::new();
        for raw in block(text, tag).unwrap_or_default() {
            let line = read_line(&raw)?;
            let key: String = line.name.to_lowercase().chars().filter(|c| c.is_ascii_alphanumeric()).collect();
            let bare = key.strip_prefix("is").or_else(|| key.strip_prefix("clan")).or_else(|| key.strip_prefix("cl")).unwrap_or(&key);
            if let Some(n) = fire_control_of(&key) {
                data.fire_control = n;
                continue;
            }
            // CASE keeps a plain name, as on a 'Mech: `damage_resolution::get_case_tier` looks for it
            if bare == "case" || bare == "caseii" {
                slots.push(Slot::name(if bare == "case" { "CASE" } else { "CASE II" }));
                continue;
            }
            let mut known = true;
            match bare {
                "armoredchassis" => data.armored_chassis = true,
                "environmentalsealedchassis" | "environmentalsealing" => data.sealed = true,
                "amphibiouschassis" => data.chassis.floats = true,
                "flotationhull" => data.chassis.floats = true, // not in our equipment table: the Battle Value reads the flag
                "omnichassismod" => data.omni = true,
                "offroadchassis" => off_road = true,
                "monocyclechassismod" | "bicyclechassismod" => data.chassis.cycle = true,
                "svdunebuggychassis" => data.chassis.dune_buggy = true,
                "snowmobilechassis" => data.chassis.snowmobile = true,
                _ => {
                    // a Combat Vehicle's chassis changes stay in its equipment (the Battle Value counts them)
                    data.chassis.floats |= bare.contains("flotationhull") || bare.contains("amphibiouschassis");
                    data.chassis.dune_buggy |= bare.contains("dunebuggy");
                    known = false;
                }
            }
            if known {
                continue;
            }
            data.tow.pulls |= bare == "svchassismodtractor" || bare == "hitch" && location != "Front";
            if NO_EFFECT.contains(&bare) || NO_EFFECT.contains(&key.as_str()) {
                idle.push(line.name.clone());
                continue;
            }
            if let Some((e, gun)) = crate::infantry::small_arm(&line.name, mech.items.len()).filter(|_| tons < 5.0) {
                if line.sponson {
                    data.sponsons.push(gun.item);
                }
                slots.push(Slot::Item(gun.item));
                mech.items.push(e);
                data.small_arms.push(gun);
                continue;
            }
            let prefix = if clan { "Clan " } else { "IS " };
            let name = [line.name.clone(), format!("{}{}", prefix, line.name)].into_iter().find(|n| db.lookup_equipment(n).is_some());
            let Some(name) = name else {
                unknown.push(line.name.clone());
                continue;
            };
            let mut made = crate::mtf_parser::build_crit_list(db, &[name], &mut special, false, &mut mech.items, out);
            let slot = made.remove(0);
            if let Slot::Item(id) = slot {
                // a vehicle has no heat track: whatever its weapons make, its sinks were built to take (TW p.158)
                mech.items[id].heat = mech.items[id].heat.map(|_| 0);
                if line.sponson {
                    data.sponsons.push(id);
                }
                if let Some(n) = line.shots {
                    mech.items[id].name = format!("{} ({})", mech.items[id].name, n); // `ammo::attach_ammo` reads the rounds there
                }
                if let (Some(n), None) = (line.size, mech.items[id].tonnage) {
                    mech.items[id].tonnage = Some(n);
                }
            }
            slots.push(slot);
        }
        mech.crits.insert(location.to_string(), slots);
    }
    // vehicular jump jets: 1 Jumping MP each (TO:AUE p.160)
    mech.base_jump_mp = mech.items.iter().filter(|i| i.name.to_lowercase().ends_with("vehiclejumpjet")).count() as i64;
    if let Some(f) = data.flight.as_mut() {
        f.jet_booster = mech.items.iter().any(|i| i.name.to_lowercase().replace(' ', "").contains("vtoljetbooster"));
    }
    data.chassis.road_bound = support && motive == Motive::Wheeled && !off_road;
    if !unknown.is_empty() {
        unknown.sort();
        unknown.dedup();
        return Err(format!("unmodeled equipment: {}", unknown.join(", ")));
    }
    if !idle.is_empty() {
        out.push_str(&format!("NOTE: no effect in play: {}.\n", idle.join(", ")));
    }
    if !special.is_empty() {
        out.push_str("\nNOTE: this unit has equipment with special rules not yet fully modeled by this sim (see FOR LATER in main.py's header docstring):\n");
        for (name, reference) in &special {
            out.push_str(&format!("  - {} (ref: {})\n", name, reference.as_deref().unwrap_or("None")));
        }
        out.push('\n');
    }
    mech.kind_data = Some(Box::new(KindData::Vehicle(data)));
    crate::mech_state::snapshot_round_capability(&mut mech);
    Ok(mech)
}
