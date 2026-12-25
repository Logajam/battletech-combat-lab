//! What the unit list and the unit editor ask of the engine about ONE unit file: its list entry with the Battle Value
//! (`describe_unit`), its internal structure (`unit_structure`) and the equipment it can be built from (`equipment_list`).
//! Pure functions of the unit text, shared by the desktop Lab (catalog.rs) and the browser build (engine/wasm).
use serde_json::{json, Value};

/// One unit of the list: name, tons, Battle Value (with the default pilot, 4 / 5), tech base.
pub fn describe_unit(db: &'static btsim_core::equipment::EquipmentDb, cfg: &btsim_core::config::Config, id: &str, source: &str, text: &str) -> Value {
    if btsim_core::unit_kind::is_blk(text) {
        return describe_other(db, cfg, id, source, text);
    }
    // header keys are written "mass:" in some files and "Mass:" in others
    let field = |key: &str| {
        text.lines().find_map(|l| (l.len() >= key.len() && l.is_char_boundary(key.len()) && l[..key.len()].eq_ignore_ascii_case(key)).then(|| l[key.len()..].trim().to_string())).unwrap_or_default()
    };
    // an old-layout file has no "chassis:" line: its name and model are the bare second and third lines (mtf_parser.rs reads them so; the list showed such a unit with no name)
    let (chassis, model) = if text.lines().any(|l| l.get(..8).is_some_and(|k| k.eq_ignore_ascii_case("chassis:"))) { (field("chassis:"), field("model:")) } else { let mut l = text.lines().skip(1).map(|l| l.trim().to_string()); (l.next().unwrap_or_default(), l.next().unwrap_or_default()) };
    let name = format!("{} {}", chassis, model).trim().to_string();
    let num = |key: &str| field(key).parse::<i64>().ok();
    // Mekbay-style details (CL13), read straight from the file's header and tables: no engine needed
    // every "<location> armor:N" line, front and rear alike; the key's case varies between files ("LA Armor" / "LA armor":
    // a quarter of the library writes it lower case, which summed to 0 until 2026-11-15), and the bare "armor:" header
    // (the armor type) has no location in front of it, so " armor" with the space leaves it out
    let armor: i64 = text.lines().filter_map(|l| {
        let (k, v) = l.split_once(':')?;
        k.trim_end().to_ascii_lowercase().ends_with(" armor").then(|| v.trim().parse::<i64>().ok()).flatten()
    }).sum::<i64>();
    let sinks = field("heat sinks:");
    let (sink_n, sink_kind) = sinks.split_once(' ').map(|(n, k)| (n.parse::<i64>().ok(), k.to_string())).unwrap_or((sinks.parse::<i64>().ok(), String::new()));
    // weapons: the lines after "Weapons:N" until the first blank line, each "Name, Location" (a leading "2 " style count is not used by .mtf)
    let mut weapons: std::collections::BTreeMap<String, i64> = Default::default();
    let mut lines = text.lines();
    while let Some(l) = lines.next() {
        if l.len() > 8 && l[..8].eq_ignore_ascii_case("weapons:") {
            for w in lines.by_ref().take_while(|w| !w.trim().is_empty()) {
                let n = w.split(',').next().unwrap_or("").trim();
                let n = n.trim_start_matches(|c: char| c.is_ascii_digit()).trim().trim_start_matches('x').trim();
                // one name for one item (the owner, 2026-12-09: two "C3 master" suggestions): the files spell an item several ways
                // ("ISC3MasterComputer", "C3 Computer [Master]"), so each is written as the engine's own name for it; one the engine
                // does not know keeps its spelling
                let n = db.lookup_equipment(n).or_else(|| db.lookup_equipment(&c3_master_name(n))).map(|e| e.canonical_name().to_string()).unwrap_or_else(|| n.to_string());
                if !n.is_empty() { *weapons.entry(n).or_insert(0) += 1; }
            }
            break;
        }
    }
    let base = json!({"id": id, "name": name, "chassis": chassis, "clanname": field("clanname:"), "model": model, "source": source, "tons": field("mass:").parse::<i64>().ok(), "tech": field("techbase:"), "era": field("era:").parse::<i64>().ok(),
        "config": field("config:"), "role": field("role:"), "rules": num("rules level:"), "book": field("source:"),
        "walk": num("walk mp:"), "jump": num("jump mp:"), "armor": armor, "sinks": sink_n, "sink_kind": sink_kind,
        "engine": field("engine:"), "armor_type": field("armor:"), "structure": field("structure:"),
        "weapons": weapons.into_iter().collect::<Vec<_>>()});
    let tech_upper = field("techbase:").to_uppercase();
    let tech_prefix = if tech_upper.starts_with("CLAN") || tech_upper.contains("MIXED (CLAN") { "CL" } else { "IS" };
    let mut out = String::new();
    let parsed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut m = btsim_core::unit_kind::parse_unit(db, text, &mut out)?;
        // the list's BV is the 4 / 5 pilot's (skill factor 1.00); the page scales it by the skill table for other pilots
        m.gunnery = 4;
        m.piloting = 5;
        // EVERYTHING the unit carries, for the advanced search (the owner, 2026-12-09: a search for C3i found about 30 units, not the 180 there are): the
        // file's Weapons: list holds only the weapons and a few items, but most equipment (a C3 computer, ECM, CASE, jump jets...) is written only
        // in the critical slots. Each item is counted once however many slots it fills; heat sinks have their own filter, ammunition is not carried
        // equipment; each is written as the engine's own name for it.
        let kind = btsim_core::unit_kind::type_word(&m);
        let mut seen = std::collections::HashSet::new();
        let mut carried: std::collections::BTreeMap<String, i64> = Default::default();
        for slots in m.crits.values() {
            for sl in slots {
                let btsim_core::equipment::Slot::Item(id) = sl else { continue };
                if !seen.insert(*id) { continue }
                let it = &m.items[*id];
                if !matches!(it.category.as_deref(), Some("weapon") | Some("misc")) { continue }
                // a generic name ("ER Medium Laser") is the unit's own tech base's item: the Clan unit's is the Clan one (the file reader does the same for the
                // Battle Value, mtf_parser.rs TECH_PREFIX); MekBay and MegaMek likewise resolve every mounted item to ONE catalog entry
                let n = db.lookup_equipment(&it.name).or_else(|| db.lookup_equipment(&format!("{}{}", tech_prefix, it.name))).map(|e| e.canonical_name().to_string()).unwrap_or_else(|| it.name.clone());
                if n.to_ascii_uppercase().contains("HEATSINK") || n.to_ascii_uppercase().contains("HEAT SINK") || btsim_core::equipment::is_structure_or_armor_slot(&n) { continue }
                *carried.entry(n).or_insert(0) += 1;
            }
        }
        let board = btsim_core::board_parser::Board::from_json(&json!({"width": 1, "height": 1, "hexes": {}}));
        let b = btsim_core::battle::Battle::new(cfg.clone(), board, vec![m], Box::new(btsim_core::battle::TapeDice::new(vec![])));
        Ok::<(i64, Vec<(String, i64)>, Option<&str>), String>((btsim_core::battle_value::battle_value(&b, 0), carried.into_iter().collect(), kind))
    }));
    let mut v = base;
    // the engine's own complaints while reading the file (an armor type it does not know and so reads as standard, a line it
    // defaults...): kept on the unit so the odd files can be found across the library (the "witch hunt" for spaces, capitals, spellings)
    let warnings: Vec<&str> = out.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    if !warnings.is_empty() {
        v["warnings"] = json!(warnings);
    }
    match parsed {
        Ok(Ok((bv, carried, kind))) => {
            // a QuadVee or a Land-Air 'Mech: the page lists it only where the VEHICLES setting is on
            if let Some(k) = kind {
                v["kind"] = json!(k);
            }
            v["bv"] = json!(bv);
            if !carried.is_empty() {
                v["weapons"] = json!(carried);
            }
            v["ok"] = json!(true);
        }
        Ok(Err(e)) => {
            v["ok"] = json!(false);
            v["why"] = json!(e);
        }
        Err(_) => {
            v["ok"] = json!(false);
            v["why"] = json!("the engine could not read this unit");
        }
    }
    v
}

/// `describe_unit` for a `.blk` file: a vehicle, infantry, battle armor or a ProtoMech. The same names for the same things, so that the page's list, search
/// and filters need no second road; `kind` is the type's word (`unit_kind::type_word`), `walk` a vehicle's Cruising MP, and what a type does not have
/// (heat sinks) is left out.
fn describe_other(db: &'static btsim_core::equipment::EquipmentDb, cfg: &btsim_core::config::Config, id: &str, source: &str, text: &str) -> Value {
    let field = |key: &str| {
        let (open, close) = (format!("<{}>", key), format!("</{}>", key));
        text.split_once(&open).and_then(|(_, r)| r.split_once(&close)).map(|(v, _)| v.trim().to_string()).unwrap_or_default()
    };
    let (chassis, model) = (field("Name"), field("Model"));
    // "IS Level 2", "Clan Level 3", "Mixed (IS Chassis)": the words the .mtf files use
    let kind = field("type");
    let tech = if kind.starts_with("Mixed") { kind.clone() } else if kind.starts_with("Clan") { "Clan".to_string() } else { "Inner Sphere".to_string() };
    let level: Option<i64> = kind.rsplit(' ').next().and_then(|n| n.parse().ok());
    let mut v = json!({"id": id, "name": format!("{} {}", chassis, model).trim(), "chassis": chassis, "clanname": field("clanChassisName"), "model": model, "source": source,
        "tech": tech, "era": field("year").parse::<i64>().ok(), "role": field("role"), "rules": level, "book": field("source")});
    // the names of the files this one stands for (tools/unit_twins.py): the list's search finds it by any of them
    if text.contains("<also>") {
        v["also"] = json!(field("also"));
    }
    let mut out = String::new();
    let parsed = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let value = |m: btsim_core::mech_state::Mech| {
            let board = btsim_core::board_parser::Board::from_json(&json!({"width": 1, "height": 1, "hexes": {}}));
            let b = btsim_core::battle::Battle::new(cfg.clone(), board, vec![m], Box::new(btsim_core::battle::TapeDice::new(vec![])));
            btsim_core::battle_value::battle_value(&b, 0)
        };
        let mut m = btsim_core::unit_kind::parse_unit(db, text, &mut out)?;
        m.gunnery = 4;
        m.piloting = 5;
        let mut d = json!({"kind": btsim_core::unit_kind::type_word(&m), "tons": m.mass, "walk": m.base_walk_mp, "jump": m.base_jump_mp});
        let mut carried: std::collections::BTreeMap<String, i64> = Default::default();
        for it in m.items.iter().filter(|i| matches!(i.category.as_deref(), Some("weapon") | Some("misc"))) {
            let n = db.lookup_equipment(&it.name).map(|e| e.canonical_name().to_string()).unwrap_or_else(|| it.name.clone());
            if !btsim_core::equipment::is_structure_or_armor_slot(&n) {
                *carried.entry(n).or_insert(0) += 1;
            }
        }
        d["weapons"] = json!(carried.into_iter().collect::<Vec<_>>());
        d["armor"] = json!(m.locations.values().map(|l| l.armor.as_int()).sum::<i64>());
        if m.infantry().is_some() {
            d["tons"] = Value::Null; // (`mass` counts heads there)
        }
        if let Some(x) = m.vehicle() {
            d["family"] = json!("vehicle");
            d["tons"] = json!(x.tons);
            d["hull"] = json!(if x.trailer { "trailer" } else if x.support { "support" } else { "combat" });
            if x.troop_space > 0.0 {
                d["troops"] = json!(x.troop_space);
            }
        } else if let Some(x) = m.infantry() {
            d["family"] = json!(if x.suits { "armor" } else { "infantry" });
            d["men"] = json!(x.strength);
            d["anti_mech"] = json!(x.anti_mech);
            if x.suits {
                // the Battle Value of a squad of 1, 2, ... 6 suits: the Configure unit window sets how many
                let bvs = (1..=6).map(|n| {
                    let mut m = btsim_core::unit_kind::parse_unit(db, &btsim_core::infantry::with_suits(text, n)?, &mut String::new())?;
                    m.gunnery = 4;
                    m.piloting = 5;
                    Ok(value(m))
                });
                d["bvs"] = json!(bvs.collect::<Result<Vec<i64>, String>>()?);
            }
        } else {
            d["family"] = json!("proto");
        }
        d["bv"] = json!(value(m));
        Ok::<Value, String>(d)
    }));
    let warnings: Vec<&str> = out.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    if !warnings.is_empty() {
        v["warnings"] = json!(warnings);
    }
    // the family is known even of a file the engine refuses, so the list can show it greyed out under its own button
    let family = match field("UnitType").as_str() { "Infantry" => "infantry", "BattleArmor" => "armor", "ProtoMek" | "ProtoMech" => "proto", _ => "vehicle" };
    v["family"] = json!(family);
    v["kind"] = json!(family);
    match parsed {
        Ok(Ok(d)) => {
            for (k, x) in d.as_object().unwrap() {
                v[k] = x.clone();
            }
            v["ok"] = json!(true);
        }
        Ok(Err(e)) => { v["ok"] = json!(false); v["why"] = json!(e); }
        Err(_) => { v["ok"] = json!(false); v["why"] = json!("the engine could not read this unit"); }
    }
    v
}

/// Everything a unit can be built from, for the editor's picker: the name to write in a crit slot (one the engine's
/// lookup resolves), the display name, kind (weapon / ammo / misc), tech base, crit slots, tons (None when the database has
/// none) and, for a weapon, heat, damage and Battle Value.
pub fn equipment_list(db: &btsim_core::equipment::EquipmentDb) -> Vec<Value> {
    let mut out: Vec<Value> = db.entries.values().map(|e| {
        let tech = e.opt_str("tech_base").unwrap_or_default();
        let prefix = if tech == "Clan" { "CL" } else { "IS" };
        let aliases: Vec<String> = e.get("aliases").and_then(|a| a.as_array()).map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default();
        // a name without spaces that starts IS / CL, as the unit files write it; else the first alias, spaces taken out
        let key = aliases.iter().find(|a| !a.contains(' ') && a.starts_with(prefix)).cloned()
            .or_else(|| aliases.iter().find(|a| !a.contains(' ')).cloned())
            .unwrap_or_else(|| e.canonical_name().replace(' ', ""));
        json!({"k": key, "n": e.canonical_name(), "cat": e.category().unwrap_or_default(), "dt": e.opt_str("damage_type"), "tech": tech, "slots": e.slots(),
               "tons": e.tonnage(), "heat": e.opt_i64("heat"), "dmg": e.opt_i64("damage_per_shot"), "bv": e.opt_i64("battle_value"),
               // every spelling the engine resolves to this item, lower case without spaces: how the page recognises a crit slot
               "al": aliases.iter().map(|a| a.to_lowercase().replace(' ', "")).collect::<Vec<_>>()})
    }).collect();
    out.sort_by(|a, b| a["n"].as_str().cmp(&b["n"].as_str()));
    out
}

/// The unit's ammunition bins and what each may be loaded with (backlog N5, the Configure unit window): [{"loc", "slot"
/// (its first slot, from 0), "name", "munition" (what it is loaded with now; an ATM bin's kind), "shots" (rounds in the bin), "choices"}],
/// "whole" (true for a one-shot weapon or a dispenser: no half load), every bin, every one-shot weapon (its own bin, Core p.182) and every vehicular mine dispenser (one mine type for both its shots,
/// TO:AUE p.136); "choices" always holds at least the loaded round, so every one shows a choice. The keys
/// are what a FORCES entry's "ammo" names ("<loc>:<slot>"; setup.rs). Empty when the file does not parse.
pub fn unit_bins(db: &btsim_core::equipment::EquipmentDb, cfg: &btsim_core::config::Config, text: &str) -> Value {
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let m = btsim_core::unit_kind::parse_unit(db, text, &mut String::new()).ok()?;
        let board = btsim_core::board_parser::Board::from_json(&json!({"width": 1, "height": 1, "hexes": {}}));
        let mut b = btsim_core::battle::Battle::new(cfg.clone(), board, vec![m], Box::new(btsim_core::battle::TapeDice::new(vec![])));
        btsim_core::ammo::attach_ammo(&mut b, 0);
        let mut out = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for (loc, slots) in &b.units[0].crits {
            for (i, s) in slots.iter().enumerate() {
                let btsim_core::equipment::Slot::Item(id) = s else { continue };
                if !seen.insert(*id) {
                    continue;
                }
                let e = &b.units[0].items[*id];
                // a vehicular mine dispenser: both shots are one mine type, chosen before play (TO:AUE p.136); only conventional
                // mines are built (mine_dispenser.rs)
                if btsim_core::mine_dispenser::is_dispenser(&b, 0, *id) {
                    let trooper = b.units[0].infantry().and_then(|d| d.tools.iter().find(|t| t.item == *id)).and_then(|t| t.carriers.first().copied());
                    let name = trooper.map_or_else(|| e.name.clone(), |t| format!("{} (trooper {})", e.name, t));
                    let k = btsim_core::mine_dispenser::loaded(&b, 0, *id);
                    out.push(json!({"loc": loc, "slot": i, "name": name, "munition": k, "shots": btsim_core::mine_dispenser::SHOTS_PER_DISPENSER, "choices": btsim_core::mine_dispenser::MINE_KINDS, "whole": true}));
                    continue;
                }
                let one_shot = e.one_shot == Some(true) && e.category.as_deref() != Some("ammo");
                if !one_shot && (e.category.as_deref() != Some("ammo") || e.torpedo == Some(true)) {
                    continue;
                }
                let current = btsim_core::ammo::bin_current(&b, 0, *id);
                let mut choices: Vec<String> = btsim_core::ammo::bin_choices(&b, 0, *id).into_iter().map(String::from).collect();
                if !choices.contains(&current) {
                    choices.insert(0, current.clone());
                }
                let shots = if one_shot { Some(1) } else { e.shots_left };
                out.push(json!({"loc": loc, "slot": i, "name": e.name, "munition": current, "shots": shots, "choices": choices, "whole": one_shot}));
            }
        }
        Some(out)
    }));
    json!(r.ok().flatten().unwrap_or_default())
}

/// Does the unit carry a command console (Core p.203: a second MechWarrior)? For the Configure unit window's second set of skills.
pub fn unit_console(db: &btsim_core::equipment::EquipmentDb, text: &str) -> bool {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| btsim_core::unit_kind::parse_unit(db, text, &mut String::new()).ok().is_some_and(|m| btsim_core::mech_state::has_command_console(&m)))).unwrap_or(false)
}

/// The starting states a unit offers in the Configure unit window (Batch 4): [{"key", "label", "kind": "gear" | "weapon" | "bombast",
/// "on"}], `on` being how it begins when nothing is chosen. Keys are what a FORCES entry's "start" names (setup.rs). Gear: the activated
/// systems and items of Core p.180; bombast lasers begin charged or not (p.185). Empty when the file does not parse.
pub fn unit_start(db: &btsim_core::equipment::EquipmentDb, cfg: &btsim_core::config::Config, text: &str) -> Value {
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let m = btsim_core::unit_kind::parse_unit(db, text, &mut String::new()).ok()?;
        let board = btsim_core::board_parser::Board::from_json(&json!({"width": 1, "height": 1, "hexes": {}}));
        let mut b = btsim_core::battle::Battle::new(cfg.clone(), board, vec![m], Box::new(btsim_core::battle::TapeDice::new(vec![])));
        let mut out = Vec::new();
        // a Land-Air 'Mech (not a bimodal one) and a QuadVee start in either form (setup.rs `apply_start_states`)
        if let Some(s) = &b.units[0].shift {
            match &s.wing {
                Some(w) if !w.bimodal => out.push(json!({"key": "airmech_mode", "label": "Starts as", "kind": "form", "on": false, "names": ["AirMech", "'Mech"]})),
                Some(_) => {}
                None => out.push(json!({"key": "vehicle_mode", "label": "Starts as", "kind": "form", "on": false, "names": ["Vehicle", "'Mech"]})),
            }
        }
        for (kind, label, page) in btsim_core::equipment_systems::ACTIVATED {
            if btsim_core::equipment_systems::has_activated(&b.units[0], kind) {
                out.push(json!({"key": kind, "label": format!("{} ({})", label, page), "kind": "gear", "on": true}));
            }
        }
        for id in 0..b.units[0].items.len() {
            if let Some((page, weapon)) = btsim_core::equipment_systems::activated_item(&b.units[0], id) {
                let e = &b.units[0].items[id];
                out.push(json!({"key": format!("item:{}", id), "label": format!("{} ({})", e.name, page), "kind": if weapon { "weapon" } else { "gear" }, "on": true}));
            }
        }
        let on = cfg.has("STUB_BOMBAST_START") && cfg.s("STUB_BOMBAST_START") == "charged";
        for id in 0..b.units[0].items.len() {
            if btsim_core::bombast::is_bombast_item(&b, 0, id) {
                out.push(json!({"key": format!("bombast:{}", id), "label": format!("{} starts charged (p.185)", b.units[0].items[id].name), "kind": "bombast", "on": on}));
            }
        }
        let _ = &mut b;
        Some(out)
    }));
    json!(r.ok().flatten().unwrap_or_default())
}

/// Everything the page asks of a unit file's text at once: its list entry, structure, ammunition, starting states, second warrior and C3, and for a
/// `.blk` unit its record sheet (the 'Mech sheet and editor read the .mtf text themselves).
pub fn unit_eval(db: &'static btsim_core::equipment::EquipmentDb, cfg: &btsim_core::config::Config, text: &str) -> Value {
    let mut v = json!({"unit": describe_unit(db, cfg, "(edited)", "custom", text), "structure": unit_structure(db, text), "bins": unit_bins(db, cfg, text),
        "start": unit_start(db, cfg, text), "console": unit_console(db, text), "c3": unit_c3(db, cfg, text)});
    if btsim_core::unit_kind::is_blk(text) {
        v["sheet"] = unit_sheet(db, text);
    }
    v
}

/// A `.blk` unit's locations with their armor and structure, and what sits where: {"locations": [[name, armor, structure]], "gear": [[place, item, count]]}.
fn unit_sheet(db: &btsim_core::equipment::EquipmentDb, text: &str) -> Value {
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let m = btsim_core::unit_kind::parse_unit(db, text, &mut String::new()).ok()?;
        let locations: Vec<Value> = m.locations.iter().map(|(l, v)| json!([l, v.armor.as_int(), v.structure.as_int()])).collect();
        let mut gear: Vec<(String, String, i64)> = Vec::new();
        for (place, slots) in m.crits.iter() {
            let mut seen = std::collections::HashSet::new();
            for s in slots {
                let btsim_core::equipment::Slot::Item(id) = s else { continue };
                let name = m.items[*id].name.clone();
                if !seen.insert(*id) || btsim_core::equipment::is_structure_or_armor_slot(&name) {
                    continue;
                }
                match gear.iter_mut().find(|g| g.0 == *place && g.1 == name) {
                    Some(g) => g.2 += 1,
                    None => gear.push((place.clone(), name, 1)),
                }
            }
        }
        Some(json!({"locations": locations, "gear": gear}))
    }));
    r.ok().flatten().unwrap_or(Value::Null)
}

/// The C3 a unit carries, for the Configure team window (N6): "master", "slave", "master+slave", "c3i", boosted marked
/// "(boosted)", or null.
pub fn unit_c3(db: &btsim_core::equipment::EquipmentDb, cfg: &btsim_core::config::Config, text: &str) -> Value {
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let m = btsim_core::unit_kind::parse_unit(db, text, &mut String::new()).ok()?;
        let names: Vec<String> = m.items.iter().map(|e| e.canonical.as_deref().unwrap_or(&e.name).to_uppercase().replace([' ', '-', '_'], "")).collect();
        let board = btsim_core::board_parser::Board::from_json(&json!({"width": 1, "height": 1, "hexes": {}}));
        let _ = (cfg, board);
        let c3i = names.iter().any(|n| n.contains("C3I") || n.contains("IMPROVEDC3"));
        let master = names.iter().any(|n| n.contains("C3MASTER") || n.contains("C3COMPUTER[MASTER]"));
        let slave = names.iter().any(|n| n.contains("C3SLAVE") || n.contains("C3BOOSTEDSYSTEMSLAVE") || n.contains("C3COMPUTER[SLAVE]"));
        let boosted = names.iter().any(|n| n.contains("C3") && n.contains("BOOSTED"));
        let nova = names.iter().any(|n| n.contains("NOVACEWS") || n.contains("CLNCEWS"));
        // the Master computers it carries (a company Master often has two: each spare one runs a lance of its own, c3.rs `illegal_links`)
        let masters = names.iter().filter(|n| !n.contains("C3I") && !n.contains("EMERGENCY") && (n.contains("C3MASTER") || n.contains("C3COMPUTER[MASTER]"))).count();
        let kind = if c3i { "c3i" } else if master && slave { "master+slave" } else if master { "master" } else if slave { "slave" } else if nova { "nova" } else { return None };
        Some(json!({"kind": kind, "boosted": boosted, "masters": masters, "nova": nova, "v": 2}))
    }));
    r.ok().flatten().unwrap_or(Value::Null)
}

/// Each location's internal structure for the unit file `text`, as the engine reads it ({"Left Arm": 17, ...}); the editor
/// limits armor to twice this (a head to 9). Empty when the file does not parse.
pub fn unit_structure(db: &btsim_core::equipment::EquipmentDb, text: &str) -> Value {
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let mut out = String::new();
        btsim_core::unit_kind::parse_unit(db, text, &mut out).map(|m| m.locations.iter().map(|(l, v)| (l.clone(), json!(v.structure.as_int()))).collect::<serde_json::Map<String, Value>>())
    }));
    match r { Ok(Ok(m)) => Value::Object(m), _ => json!({}) }
}

/// The owner, 2026-12-09: "C3 masters of any variety include the same functionality of a TAG ... There are only 2 types of C3 master, C3 Master
/// and Boosted C3 Master." The files write a master many ways ("C3 Computer (Master)", "C3 Master with TAG", "C3 Boosted System (Master)"):
/// for the search list each is one of the two. Anything that is not a master comes back unchanged.
fn c3_master_name(raw: &str) -> String {
    let k = raw.to_ascii_lowercase();
    if !k.contains("c3") || !k.contains("master") || k.contains("slave") || k.contains("emergency") { return raw.to_string(); }
    if k.contains("boost") { "ISC3MasterBoostedSystemUnit" } else { "ISC3MasterUnit" }.to_string()
}

#[cfg(test)]
mod tests {
    use serde_json::Value;

    /// A unit file out of the unit pack (data/meks.zip), by the end of its path (read with unzip, as the core tests read their
    /// packs, so this file needs no zip crate where the browser build includes it).
    fn unit(path_end: &str) -> String {
        let pack = concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/meks.zip");
        let list = std::process::Command::new("unzip").args(["-Z1", pack]).output().unwrap();
        let list = String::from_utf8_lossy(&list.stdout).to_string();
        let name = list.lines().find(|n| n.ends_with(path_end)).unwrap_or_else(|| panic!("{} not in the pack", path_end)).to_string();
        let out = std::process::Command::new("unzip").args(["-p", pack, &name]).output().unwrap();
        String::from_utf8_lossy(&out.stdout).to_string()
    }

    fn bins(path_end: &str) -> Vec<Value> {
        let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../defaults/config.json")).unwrap();
        let cfg = btsim_core::config::Config::from_json(&serde_json::from_str(&text).unwrap());
        super::unit_bins(btsim_core::equipment::EquipmentDb::shared(), &cfg, &unit(path_end)).as_array().unwrap().clone()
    }

    fn choices(v: &Value) -> Vec<&str> {
        v["choices"].as_array().unwrap().iter().map(|c| c.as_str().unwrap()).collect()
    }

    /// The owner, 2026-12-21: a Clan 'Mech has two names and both must be searchable. Cause: the list entry read only chassis: and
    /// model:, so the clanname: line (Timber Wolf for the Mad Cat) never reached the picker.
    #[test]
    fn the_list_entry_carries_the_clan_name() {
        let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../../data/Black Hawk (Nova) F.mtf")).unwrap();
        let cfg_text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../defaults/config.json")).unwrap();
        let cfg = btsim_core::config::Config::from_json(&serde_json::from_str(&cfg_text).unwrap());
        let v = super::describe_unit(btsim_core::equipment::EquipmentDb::shared(), &cfg, "x", "project", &text);
        assert_eq!(v["clanname"], "Nova");
        assert_eq!(v["chassis"], "Black Hawk");
    }

    #[test]
    fn every_bin_offers_a_choice_and_atm_bins_take_any_kind() {
        let b = bins("/Crossbow C.mtf");
        assert!(!b.is_empty());
        assert!(b.iter().all(|x| !choices(x).is_empty()), "every bin shows a choice: {:?}", b);
        let atm: Vec<&Value> = b.iter().filter(|x| x["name"].as_str().unwrap().contains("ATM")).collect();
        assert!(atm.len() >= 3);
        assert!(atm.iter().all(|x| choices(x) == vec!["standard", "er", "he"]), "Core p.186: {:?}", atm);
        let kinds: Vec<&str> = atm.iter().map(|x| x["munition"].as_str().unwrap()).collect();
        assert!(kinds.contains(&"er") && kinds.contains(&"he") && kinds.contains(&"standard"), "{:?}", kinds);
        let hmg = b.iter().find(|x| x["name"].as_str().unwrap().contains("Machine Gun")).unwrap();
        assert_eq!(choices(hmg), vec!["standard"], "a bin with one round still shows it");
    }

    #[test]
    fn a_one_shot_launcher_is_its_own_bin_with_its_launchers_rounds() {
        let b = bins("/Commando COM-9S.mtf");
        let os: Vec<&Value> = b.iter().filter(|x| x["name"].as_str().unwrap().contains("OS")).collect();
        assert!(!os.is_empty(), "{:?}", b);
        for x in os {
            assert_eq!(x["shots"], 1);
            assert_eq!(x["munition"], "standard");
            assert!(choices(x).contains(&"inferno"), "Core p.182: any munition its launcher takes: {:?}", x);
        }
    }

    #[test]
    fn a_mine_dispenser_offers_one_mine_type_for_both_shots() {
        let b = bins("/Vandal LI-OB.mtf");
        let d = b.iter().find(|x| x["name"].as_str().unwrap().contains("MineDispenser")).unwrap_or_else(|| panic!("{:?}", b));
        assert_eq!(choices(d), btsim_core::mine_dispenser::MINE_KINDS.to_vec(), "TO:AUE p.136: one mine type, chosen before play");
        assert_eq!(d["shots"], 2);
    }

    fn battle(path_end: &str) -> btsim_core::battle::Battle {
        let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../defaults/config.json")).unwrap();
        let cfg = btsim_core::config::Config::from_json(&serde_json::from_str(&text).unwrap());
        let db = btsim_core::equipment::EquipmentDb::shared();
        let m = btsim_core::mtf_parser::parse_mtf(db, &unit(path_end), &mut String::new()).unwrap();
        let board = btsim_core::board_parser::Board::from_json(&serde_json::json!({"width": 1, "height": 1, "hexes": {}}));
        let mut b = btsim_core::battle::Battle::new(cfg, board, vec![m], Box::new(btsim_core::battle::TapeDice::new(vec![])));
        btsim_core::ammo::attach_ammo(&mut b, 0);
        b
    }

    #[test]
    fn an_atm_bin_switched_to_high_explosive_fires_and_explodes_as_one() {
        let bins = bins("/Crossbow C.mtf");
        let er = bins.iter().find(|x| x["munition"] == "er").unwrap();
        let (loc, slot) = (er["loc"].as_str().unwrap().to_string(), er["slot"].as_u64().unwrap() as usize);
        let mut b = battle("/Crossbow C.mtf");
        btsim_core::ammo::choose_bin_munition(&mut b, 0, &loc, slot, "he");
        let btsim_core::equipment::Slot::Item(id) = b.units[0].crits[&loc][slot].clone() else { panic!() };
        let e = &b.units[0].items[id];
        assert_eq!(e.kind.as_deref(), Some("he"));
        assert!(e.name.ends_with("ATM-6 HE") || e.name.contains("ATM-6 HE"), "{}", e.name);
        assert_eq!(e.shot_damage, Some(Some(18)), "3 a missile, 6 missiles (Core p.186)");
        assert_eq!(e.explosion_damage, 18 * e.shots_left.unwrap());
    }

    #[test]
    fn a_one_shot_launcher_loaded_with_inferno_fires_inferno() {
        let os = bins("/Commando COM-9S.mtf").into_iter().find(|x| x["name"].as_str().unwrap().contains("OS")).unwrap();
        let (loc, slot) = (os["loc"].as_str().unwrap().to_string(), os["slot"].as_u64().unwrap() as usize);
        let mut b = battle("/Commando COM-9S.mtf");
        btsim_core::ammo::choose_bin_munition(&mut b, 0, &loc, slot, "inferno");
        let btsim_core::equipment::Slot::Item(w) = b.units[0].crits[&loc][slot].clone() else { panic!() };
        assert_eq!(btsim_core::fire_modes::bin_kinds(&b.units[0], w), vec![("inferno".to_string(), String::new())]);
        assert_eq!(btsim_core::ammo::take(&mut b, 0, w, Some("inferno"), None).1, "inferno");
    }
}
