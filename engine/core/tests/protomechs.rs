//! ProtoMechs on fixed dice. The expectations are worked out by hand from Total Warfare pp.41, 142, 184-187 and 258 (IO p.100 for quads and
//! ultraheavies); the Centaur's sheet: head 3/1, torso 7/5, arms 2/1, legs 4/3, main gun 2/1, Walking 6.
use btsim_core::battle::{Battle, TapeDice};
use btsim_core::board_parser::Board;
use btsim_core::config::Config;
use btsim_core::equipment::EquipmentDb;
use btsim_core::mech_state::{compute_running_mp, compute_walk_mp, DamageType, Mech};
use btsim_core::proto;
use btsim_core::unit_kind::parse_unit;

const CENTAUR: &str = include_str!("vehicles/centaur.blk");
const SIREN_4: &str = include_str!("vehicles/siren4.blk");
const QUAD: &str = include_str!("vehicles/procyon_quad.blk");

fn load(text: &str) -> Mech {
    let mut m = parse_unit(EquipmentDb::shared(), text, &mut String::new()).unwrap();
    m.team = Some("Red".into());
    m.gunnery = 4;
    m.piloting = 5;
    m
}

/// A battle of these units; `dice`: ('r', 0, a 2D6 total) or ('p', faces, a die).
fn battle(units: Vec<Mech>, dice: Vec<(char, i64, i64)>) -> Battle {
    let mut config: serde_json::Value = serde_json::from_str(include_str!("../../defaults/config.json")).unwrap();
    config["VEHICLES"] = serde_json::json!(true);
    let board = Board::from_json(&serde_json::json!({"width": 1, "height": 1, "hexes": {}}));
    let mut b = Battle::new(Config::from_json(&config), board, units, Box::new(TapeDice::new(dice)));
    for (i, m) in b.units.iter_mut().enumerate() {
        m.side_name = Some(format!("Red {}", i + 1));
    }
    b
}

fn left(b: &Battle, place: &str) -> (i64, i64) {
    let l = &b.units[0].locations[place];
    (l.armor.as_int(), l.structure.as_int())
}

#[test]
fn near_misses_and_the_two_tables() {
    let (m, q) = (load(CENTAUR), load(QUAD));
    let normal: Vec<_> = (2..=12).map(|r| proto::location_for(&m, r, false)).collect();
    assert_eq!(normal, [Some("Main Gun"), None, Some("Right Arm"), Some("Legs"), Some("Torso"), Some("Torso"), Some("Torso"), Some("Legs"), Some("Left Arm"), None, Some("Head")]);
    let special: Vec<_> = (2..=12).map(|r| proto::location_for(&m, r, true).unwrap()).collect();
    assert_eq!(special, ["Main Gun", "Legs", "Legs", "Right Arm", "Torso", "Torso", "Torso", "Left Arm", "Legs", "Legs", "Head"]);
    assert_eq!(proto::location_for(&q, 2, false), Some("Torso"), "no main gun: the torso takes it");
    assert_eq!(proto::location_for(&q, 4, false), Some("Legs"), "a quad's arms are legs");
}

#[test]
fn damage_goes_through_the_armor_to_the_boxes_and_on_to_the_torso() {
    // 5 points on the right arm (2 armor, 1 structure): the arm goes, 2 go on to the torso's armor; one point for the pilot
    let mut b = battle(vec![load(CENTAUR)], vec![('r', 0, 4)]);
    assert_eq!(proto::strike(&mut b, 0, 5, DamageType::Energy, "", false).as_deref(), Some("Right Arm"));
    assert_eq!((left(&b, "Right Arm"), left(&b, "Torso")), ((0, 0), (5, 5)));
    assert_eq!(b.units[0].proto().unwrap().boxes, [0, 0, 2, 0, 0]);
    assert_eq!(b.units[0].pilot_hits, 1);
    // the main gun is held by both arms: +2 with one gone
    assert_eq!(proto::arm_modifier(&b.units[0], &["Main Gun".to_string()]), 2);
}

#[test]
fn a_near_miss_does_nothing() {
    let mut b = battle(vec![load(CENTAUR)], vec![('r', 0, 11)]);
    assert_eq!(proto::strike(&mut b, 0, 20, DamageType::Ballistic, "", false), None);
    assert!(b.units[0].locations.iter().all(|(_, l)| !l.destroyed) && b.units[0].pilot_hits == 0);
}

#[test]
fn legs_lose_one_then_half_then_all() {
    let mut b = battle(vec![load(CENTAUR)], vec![]);
    let mp = |b: &Battle| (compute_walk_mp(&b.units[0]), compute_running_mp(&b.units[0]));
    assert_eq!(mp(&b), (6, 9));
    proto::cross(&mut b, 0, "Legs", 1);
    assert_eq!(mp(&b), (5, 8));
    proto::cross(&mut b, 0, "Legs", 1);
    assert_eq!(mp(&b), (3, 5));
    proto::cross(&mut b, 0, "Legs", 1);
    assert_eq!(mp(&b), (0, 0));
    assert!(proto::legless(&b.units[0]) && proto::can_drag(&b.units[0]) && !b.is_destroyed(0), "it fights on without legs");
}

#[test]
fn the_head_may_go_and_the_torso_may_not() {
    let mut b = battle(vec![load(CENTAUR)], vec![]);
    proto::cross(&mut b, 0, "Head", 2);
    assert!(!b.is_destroyed(0));
    assert_eq!(proto::condition_parts(&b, 0).iter().map(|x| x.1).sum::<i64>(), 2);
    assert!(proto::blind_at(&b.units[0], Some("long")) && !proto::blind_at(&b.units[0], Some("medium")));
    let mut b = battle(vec![load(CENTAUR)], vec![('p', 6, 6), ('p', 6, 5)]);
    proto::cross(&mut b, 0, "Torso", 3);
    assert!(b.is_destroyed(0));
}

#[test]
fn a_torso_box_may_take_weapon_a() {
    // Weapon A is the SRM 2, B the LRM 3: a die of 2 takes A, a second A does nothing more
    let mut b = battle(vec![load(CENTAUR)], vec![('p', 6, 2)]);
    let guns = |b: &Battle| btsim_core::damage_resolution::get_weapons(&b.units[0]).len();
    assert_eq!(guns(&b), 3);
    proto::cross(&mut b, 0, "Torso", 1);
    assert_eq!(guns(&b), 2);
}

#[test]
fn every_three_infernos_take_a_location() {
    // 7 missiles in a phase: two rolls. 5 = the legs (destroyed outright), 3 = a near miss. The pilot pays one point for the legs
    let mut b = battle(vec![load(CENTAUR)], vec![('r', 0, 5), ('r', 0, 3)]);
    proto::infernos(&mut b, 0, 4);
    proto::infernos(&mut b, 0, 3);
    assert!(!b.units[0].locations["Legs"].destroyed, "nothing before the phase ends");
    let before = b.units[0].pilot_hits;
    proto::end_of_phase(&mut b, 0);
    assert!(b.units[0].locations["Legs"].destroyed);
    assert_eq!(b.units[0].pilot_hits, before + 1);
    assert_eq!(left(&b, "Torso"), (7, 5), "infernos do no damage of their own");
}

#[test]
fn the_myomer_booster_runs_twice_its_walk_and_may_hurt() {
    let booster = |mp: i64, dice| {
        let mut b = battle(vec![load(SIREN_4)], dice);
        assert_eq!((compute_walk_mp(&b.units[0]), compute_running_mp(&b.units[0])), (10, 20));
        b.units[0].move_mode = "Run".into();
        b.units[0].mp_spent = mp;
        proto::after_move(&mut b, 0);
        b.units[0].pilot_hits
    };
    assert_eq!(booster(15, vec![]), 0, "15 MP is an ordinary run: no roll");
    assert_eq!(booster(16, vec![('r', 0, 3)]), 0);
    assert_eq!(booster(16, vec![('r', 0, 2)]), 1);
}

#[test]
fn points_of_five_move_and_withdraw_together() {
    let mut b = battle((0..7).map(|_| load(CENTAUR)).collect(), vec![]);
    let points: Vec<_> = b.units.iter().map(|m| m.proto().unwrap().point.unwrap()).collect();
    assert_eq!(points, [1, 1, 1, 1, 1, 2, 2]);
    assert_eq!(proto::turns(&b, &[0, 1, 2, 3, 4, 5, 6]), 2);
    for u in 0..2 {
        b.units[u].pilot_hits = 4; // crippled (p.258)
    }
    assert!((0..5).all(|u| !proto::withdraws(&b, u)), "two of five: the Point stays");
    b.units[2].destroyed = true;
    assert!((0..5).all(|u| proto::withdraws(&b, u)) && !proto::withdraws(&b, 5), "three: the whole Point goes, the other does not");
}

#[test]
fn arms_or_main_gun_never_both() {
    let text = CENTAUR.replace("<Right Arm Equipment>", "<Right Arm Equipment>\nCLERMicroLaser");
    let b = battle(vec![load(&text)], vec![]);
    let all = btsim_core::damage_resolution::get_weapons(&b.units[0]);
    assert_eq!(all.len(), 4);
    let mut fire = all.clone();
    assert_eq!(proto::one_grip(&b.units[0], &mut fire, &[], &mut |_| 1.0), Some("arms"));
    assert_eq!(fire.len(), 3);
}

#[test]
fn a_saved_protomech_comes_back_as_it_was() {
    let mut b = battle(vec![load(CENTAUR)], vec![]);
    proto::cross(&mut b, 0, "Legs", 2);
    let d = b.units[0].proto().unwrap();
    let back = proto::ProtoData::from_json(&d.to_json());
    assert_eq!(d.to_json(), back.to_json());
    assert_eq!(back.boxes, [0, 0, 0, 0, 2]);
}
