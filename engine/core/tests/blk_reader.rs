//! The `.blk` vehicle reader and the unit-kind questions (spec G1-G4, G6). Expected values: the files themselves; structure TM pp.98-99.
use btsim_core::equipment::{EquipmentDb, Slot};
use btsim_core::mech_state::{is_superheavy, Mech};
use btsim_core::unit_kind::{parse_unit, UnitKind};

fn load(text: &str) -> Mech {
    parse_unit(EquipmentDb::shared(), text, &mut String::new()).unwrap()
}
fn names(m: &Mech, place: &str) -> Vec<String> {
    m.crits[place].iter().map(|s| match s { Slot::Item(i) => m.items[*i].name.clone(), Slot::Name(n) => n.clone() }).collect()
}
fn body(m: &Mech) -> Vec<(String, i64, i64)> {
    m.locations.iter().map(|(l, v)| (l.clone(), v.armor.as_int(), v.structure.as_int())).collect()
}
fn row(l: &str, a: i64, s: i64) -> (String, i64, i64) {
    (l.to_string(), a, s)
}

const VEDETTE: &str = include_str!("vehicles/vedette.blk");
const MANTICORE: &str = include_str!("vehicles/manticore.blk");
const LRM_CARRIER: &str = include_str!("vehicles/lrm_carrier.blk");

#[test]
fn vedette_reads_as_its_file_says() {
    let m = load(VEDETTE);
    assert_eq!(m.kind(), UnitKind::Vehicle);
    assert_eq!((m.chassis.as_str(), m.model.as_str(), m.mass), ("Vedette Medium Tank", "", Some(50)));
    // 50 tons: 5 structure everywhere; file order Front, Right, Left, Rear, Turret
    assert_eq!(body(&m), vec![row("Front", 20, 5), row("Right", 18, 5), row("Left", 18, 5), row("Rear", 20, 5), row("Turret", 20, 5)]);
    assert_eq!(names(&m, "Front"), ["Machine Gun"]);
    assert_eq!(names(&m, "Turret").len(), 1);
    assert_eq!(names(&m, "Body").len(), 2);
    assert!(!m.locations.contains_key("Body"), "nothing can hit the body");
    assert_eq!((m.base_walk_mp, m.engine_desc.as_deref()), (5, Some("ICE Engine")));
    assert!(m.crits.values().flatten().all(|s| matches!(s, Slot::Item(_))), "no filler, engine or gyro slots");
}

#[test]
fn manticore_and_lrm_carrier() {
    let m = load(MANTICORE);
    assert_eq!(body(&m), vec![row("Front", 42, 6), row("Right", 33, 6), row("Left", 33, 6), row("Rear", 26, 6), row("Turret", 42, 6)]);
    assert_eq!(names(&m, "Turret").len(), 3);
    let c = load(LRM_CARRIER);
    assert_eq!(c.locations.len(), 4, "no turret");
    assert!(c.vehicle().unwrap().turrets.is_empty());
}

#[test]
fn right_comes_before_left() {
    let t = MANTICORE.replace("42\n33\n33\n26\n42", "42\n31\n35\n26\n42");
    assert_ne!(t, MANTICORE);
    let m = load(&t);
    assert_eq!((m.locations["Right"].armor.as_int(), m.locations["Left"].armor.as_int()), (31, 35));
}

#[test]
fn a_file_with_something_unknown_is_refused_with_the_reason() {
    let t = VEDETTE.replace("Machine Gun", "Death Ray");
    let e = parse_unit(EquipmentDb::shared(), &t, &mut String::new()).unwrap_err();
    assert_eq!(e, "unmodeled equipment: Death Ray");
    let t = VEDETTE.replace("Tracked", "Maglev");
    assert!(parse_unit(EquipmentDb::shared(), &t, &mut String::new()).unwrap_err().contains("Maglev"));
}

#[test]
fn a_heavy_vehicle_is_not_a_superheavy_mech() {
    let mut m = load(MANTICORE);
    m.mass = Some(120);
    assert!(!is_superheavy(&m));
    let mut b = Mech::new("biped");
    b.mass = Some(120);
    assert!(is_superheavy(&b));
}

#[test]
fn questions_answer_for_both_kinds() {
    let (t, b) = (load(MANTICORE), Mech::new("biped"));
    assert!(!t.tracks_heat() && !t.can_fall() && !t.can_punch_kick() && !t.has_pilot_rolls() && !t.can_have_partial_cover() && !t.damage_transfers());
    assert!(b.tracks_heat() && b.can_fall() && b.can_punch_kick() && b.has_pilot_rolls() && b.can_have_partial_cover() && b.damage_transfers());
    assert_eq!((t.height().levels, b.height().levels), (1, 2));
}

#[test]
fn a_vehicle_save_round_trips_and_a_mech_save_has_no_new_field() {
    let mut m = load(MANTICORE);
    m.assign_addresses();
    let laser = match m.crits["Front"][0] { Slot::Item(i) => i, _ => panic!() };
    {
        let v = m.vehicle_mut().unwrap();
        v.cruise_mp = 3;
        v.motive_moderate = true;
        v.stunned_through = Some(4);
        v.stabilizers.push("Turret".into());
        v.malfunctions.push(laser);
        v.turrets[0].jammed = true;
        v.motive_pending = vec![2, 4];
    }
    let j = m.to_json(&|_| String::new());
    let back = Mech::from_json(&j, &|_| 0);
    let (a, b) = (m.vehicle().unwrap(), back.vehicle().unwrap());
    // items are numbered afresh on reading: compare the weapon by its address
    assert_eq!(back.items[b.malfunctions[0]].addr, m.items[laser].addr);
    let same = |v: &btsim_core::unit_kind::VehicleData| { let mut v = v.clone(); v.malfunctions.clear(); v };
    assert_eq!(same(a), same(b));
    assert_eq!(back.to_json(&|_| String::new()), j);
    assert!(Mech::new("biped").to_json(&|_| String::new()).get("unit_kind").is_none());
}

#[test]
#[should_panic(expected = "no 'Mech hit location column")]
fn an_unknown_side_is_loud() {
    btsim_core::hit_location::table_for("above");
}

/// MegaMek still reads the older words for a tank and a ProtoMech (MekFileParser.java), so a file from another program that says them is read too.
#[test]
fn the_older_words_for_a_type_are_read() {
    let tank = include_str!("vehicles/vedette.blk");
    assert_eq!(load(&tank.replace("Tank", "Surface")).mass, load(tank).mass);
    let proto = include_str!("vehicles/centaur.blk");
    assert!(proto.contains("ProtoMek"));
    assert!(load(&proto.replace("ProtoMek", "ProtoMech")).proto().is_some());
}
