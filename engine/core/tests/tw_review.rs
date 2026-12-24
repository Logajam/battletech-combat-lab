//! What the rule-by-rule review of Total Warfare found wrong or missing (INTEGRATION__CHANGE_RECORD.md, CR-UNIT-TYPES). The expectations are worked out by
//! hand from the pages named at each.
use btsim_core::anti_mech::{self, Assault};
use btsim_core::battle::{Battle, TapeDice};
use btsim_core::board_parser::Board;
use btsim_core::config::Config;
use btsim_core::electronics;
use btsim_core::equipment::EquipmentDb;
use btsim_core::flight::may_land_on;
use btsim_core::mech_state::{compute_walk_mp, Mech};
use btsim_core::move_attacks::{pose_of, MoverIndex};
use btsim_core::unit_kind::{parse_unit, Motive};
use btsim_core::{dfa, domino, physical};

const MANTICORE: &str = include_str!("vehicles/manticore.blk"); // tracked, 60 tons
const VEDETTE: &str = include_str!("vehicles/vedette.blk"); // tracked, 50 tons
const PHOENIX: &str = include_str!("vehicles/phoenix_hawk_lam.mtf"); // a 'Mech of 50 tons, both hands
const UNDINE: &str = include_str!("vehicles/undine.blk"); // suits with UMUs
const ELEMENTAL_II: &str = include_str!("vehicles/elemental_ii.blk"); // suits with Myomer Boosters, walk 2 in the file
const SPIDER: &str = include_str!("vehicles/gladiator_spider.blk"); // suits whose only jump is a Mechanical Jump Booster
const FENRIR: &str = include_str!("vehicles/fenrir_c3.blk"); // suits with a squad C3
const LEONIDAS: &str = include_str!("vehicles/leonidas_angel.blk"); // suits with Angel ECM and improved sensors
const KOBOLD: &str = include_str!("vehicles/kobold_c3i.blk"); // suits with a squad C3i
const SLOTH: &str = include_str!("vehicles/sloth_popup.blk"); // four suits, two small lasers and a pop-up mine
const FA_SHIH: &str = include_str!("vehicles/fashih_mines.blk"); // jumping suits, a mine dispenser each
const HAWK_X2: &str = include_str!("vehicles/shadow_hawk_lam_x2.mtf"); // a 'Mech with missile racks
const CENTAUR: &str = include_str!("vehicles/centaur_z.blk"); // a ProtoMech of 5 tons with a magnetic clamp
const SYLPH: &str = include_str!("vehicles/sylph.blk"); // flying suits with a bomb rack
const AEGIS: &str = include_str!("vehicles/aegis_pd.blk"); // a suit squad with an APDS
const SEA_FOX: &str = include_str!("vehicles/sea_fox.blk"); // swimming suits with a jump booster
const GOLEM: &str = include_str!("vehicles/golem_rock.blk"); // suits
const PLATOON: &str = include_str!("vehicles/law_platoon.blk");

fn load(text: &str, side: &str, hex: &str) -> Mech {
    let mut m = parse_unit(EquipmentDb::shared(), text, &mut String::new()).unwrap();
    m.team = Some(side.into());
    m.side_name = Some(format!("{side} {hex}"));
    m.hex = Some(hex.into());
    m.facing = "S".into();
    (m.gunnery, m.piloting) = (4, 5);
    m
}

/// Clear ground, but water 2 deep in column 01 and a hill 3 high in 0505. `dice`: ('r', 0, a 2D6 total) or ('p', faces, a die).
fn battle(units: Vec<Mech>, dice: Vec<(char, i64, i64)>) -> Battle {
    let mut config: serde_json::Value = serde_json::from_str(include_str!("../../defaults/config.json")).unwrap();
    config["VEHICLES"] = serde_json::json!(true);
    let mut hexes = serde_json::Map::new();
    for x in 1..=9 {
        for y in 1..=9 {
            let hex = match (x, y) {
                (1, _) => serde_json::json!({"level": -2, "surface_level": 0, "depth": 2, "features": {"water": ["2"]}, "impassable": false}),
                (5, 5) => serde_json::json!({"level": 3, "features": {}, "impassable": false}),
                _ => serde_json::json!({"level": 0, "features": {}, "impassable": false}),
            };
            hexes.insert(format!("{x:02}{y:02}"), hex);
        }
    }
    let board = Board::from_json(&serde_json::json!({"width": 9, "height": 9, "hexes": hexes}));
    Battle::new(Config::from_json(&config), board, units, Box::new(TapeDice::new(dice)))
}

fn charges(b: &Battle, mover: usize, target: usize) -> usize {
    MoverIndex::new(b, mover, None, &mut Default::default()).charge_states(b, &pose_of(b, target)).len()
}

/// TW p.148.
#[test]
fn a_mech_does_not_charge_a_vehicle_but_a_vehicle_charges_both() {
    let b = battle(vec![load(PHOENIX, "Red", "0303"), load(MANTICORE, "Blue", "0306"), load(VEDETTE, "Red", "0309")], vec![]);
    assert_eq!(charges(&b, 0, 1), 0);
    assert!(charges(&b, 2, 1) > 0);
    assert!(charges(&b, 1, 0) > 0);
}

/// TW pp.149-150: a tank is one level tall and takes the blow on its Front column.
#[test]
fn a_death_from_above_on_a_tank() {
    let b = battle(vec![load(PHOENIX, "Red", "0303"), load(MANTICORE, "Blue", "0306")], vec![]);
    assert_eq!((pose_of(&b, 1).height, pose_of(&b, 0).height), (1, 2));
    assert_eq!(dfa::table_and_side(false, true, "rear"), ("standard", "front"));
    assert_eq!(dfa::table_and_side(false, false, "left"), ("punch", "left"));
    assert_eq!(dfa::table_and_side(true, false, "left"), ("standard", "rear"));
}

/// TW p.152: whoever drops into a hex of infantry does not strike it; a tank there is struck at on 7.
#[test]
fn nothing_falls_on_infantry() {
    let mut b = battle(vec![load(PHOENIX, "Red", "0505"), load(PLATOON, "Blue", "0506")], vec![]);
    assert!(!domino::displace_into_occupied(&mut b, 0, "0506", 3, 3, "pushed"));
    assert_eq!(b.units[0].hex.as_deref(), Some("0506"));
    assert_eq!(b.units[1].hex.as_deref(), Some("0506"), "they share it");
    let mut b = battle(vec![load(PLATOON, "Red", "0505"), load(MANTICORE, "Blue", "0506")], vec![]);
    assert!(!domino::displace_into_occupied(&mut b, 0, "0506", 3, 3, "pushed"), "nor does infantry fall on anyone");
}

/// TW p.55: a WiGE on water stands on clear ground, however shallow.
#[test]
fn a_wige_sets_down_on_shallows() {
    let hex = |depth: i64| {
        let b = Board::from_json(&serde_json::json!({"width": 1, "height": 1, "hexes": {"0101": {"level": 0, "depth": depth, "features": {"water": [depth.to_string()]}, "impassable": false}}}));
        b.hexes["0101"].clone()
    };
    for depth in 0..=2 {
        assert!(may_land_on(&hex(depth), Motive::Wige, Default::default()), "depth {depth}");
        assert!(!may_land_on(&hex(depth), Motive::Vtol, Default::default()), "depth {depth}");
    }
}

/// TW p.222: a swarm drowns with its 'Mech, but not suits that swim.
#[test]
fn a_swarm_with_umus_lives_under_water() {
    for (text, lives) in [(UNDINE, true), (GOLEM, false)] {
        let mut b = battle(vec![load(PHOENIX, "Red", "0105"), load(text, "Blue", "0105")], vec![]);
        b.units[1].infantry_mut().unwrap().swarming = Some((0, 1));
        anti_mech::ride(&mut b);
        assert_eq!(b.is_destroyed(1), !lives, "{}", b.units[1].chassis);
    }
}

/// TW p.151: 50 tons / 3 = 17 to infantry in the hex, by itself; then a Piloting roll or the damage of a fall. One fist at a tank, at +2.
#[test]
fn a_prone_mech_and_what_shares_its_hex() {
    let mut b = battle(vec![load(PHOENIX, "Red", "0303"), load(GOLEM, "Blue", "0303"), load(MANTICORE, "Blue", "0303"), load(PHOENIX, "Blue", "0304")], vec![]);
    assert!(!physical::attack_options(&mut b, 0, 1, None).contains_key("thrash"), "not standing");
    b.units[0].prone = true;
    let o = physical::attack_options(&mut b, 0, 1, None);
    assert_eq!(o.len(), 1);
    assert_eq!(o["thrash"][0].damage.f(), 17.0);
    assert_eq!(physical::base_tn_for(&b, 0, 1) + o["thrash"][0].mod_, 2, "it cannot miss");
    b.units[0].prone = false;
    b.units[0].prone = true;
    let o = physical::attack_options(&mut b, 0, 2, None);
    assert_eq!((o.len(), o["prone punch"].len()), (1, 2), "either fist, one of them");
    assert_eq!((o["prone punch"][0].damage.f(), o["prone punch"][0].mod_), (5.0, 1), "a punch is -1 (Core p.77), prone +2");
    assert!(physical::attack_options(&mut b, 0, 3, None).is_empty(), "nothing at a 'Mech (Core p.77)");
    b.units[0].locations.get_mut("Left Arm").unwrap().destroyed = true;
    assert!(physical::attack_options(&mut b, 0, 2, None).is_empty(), "no arm to prop it up");
}

/// TW pp.151, 216: a thrash is left out of the division by ten: a trooper a point, twice as many in the open.
#[test]
fn a_thrash_takes_a_trooper_a_point() {
    let mut b = battle(vec![load(PHOENIX, "Red", "0303"), load(PLATOON, "Blue", "0303")], vec![]);
    let men = |b: &Battle| btsim_core::infantry::alive(&b.units[1]);
    let before = men(&b);
    btsim_core::infantry_fire::frenzied(&mut b, 1, 4, "thrash");
    let kit = b.units[1].infantry().unwrap().divisor; // (its armor divides that: TW p.216, TO:AUE p.129)
    assert_eq!(before - men(&b), (8.0 / kit).ceil() as i64);
}

/// TW pp.142, 220: TAG cannot designate infantry, and infantry that has used its own makes no leg attack that turn.
#[test]
fn tag_and_infantry() {
    let mut b = battle(vec![load(PHOENIX, "Red", "0304"), load(PLATOON, "Blue", "0304")], vec![]);
    b.units[1].infantry_mut().unwrap().anti_mech = true; // (trained for it)
    assert!(anti_mech::number(&b, 1, 0, Assault::Swarm).is_some());
    let any = 0;
    b.units[1].items[any].name = "Light TAG".into();
    b.units[1].weapons_fired_this_turn = Some([any].into_iter().collect());
    assert!(anti_mech::number(&b, 1, 0, Assault::Swarm).is_none());
}

/// TW p.139: a tank that rests for a turn sheds its iNarc pods, not a Narc beacon.
#[test]
fn a_resting_tank_sheds_its_inarc_pods() {
    let mut b = battle(vec![load(MANTICORE, "Red", "0303"), load(VEDETTE, "Blue", "0306")], vec![]);
    let owner = b.units[1].side_name.clone().unwrap();
    for kind in ["haywire", "homing"] {
        electronics::attach_pod(&mut b.units[0], "Front", &owner, kind);
    }
    b.units[0].move_mode = "Walk".into();
    electronics::shed_pods(&mut b, 0);
    assert_eq!(b.units[0].narc_pods.len(), 2, "it moved");
    b.units[0].move_mode = "Stand Still".into();
    electronics::shed_pods(&mut b, 0);
    assert_eq!(b.units[0].narc_pods.iter().map(|p| p.kind.as_str()).collect::<Vec<_>>(), ["homing"], "a beacon of a unit without an iNarc launcher stays");
}

/// TO:AUE p.99: a Myomer Booster gives Ground MP (2 to a medium suit) and 2 damage a trooper to leg and swarm attacks.
#[test]
fn a_myomer_booster_hits_harder() {
    let without = ELEMENTAL_II.replace("CLBAMyomerBooster:Body", "");
    let (boosted, plain) = (load(ELEMENTAL_II, "Blue", "0304"), load(&without, "Blue", "0304"));
    assert_eq!((compute_walk_mp(&boosted), compute_walk_mp(&plain)), (4, 2));
    assert_eq!(anti_mech::swarm_damage(&boosted), anti_mech::swarm_damage(&plain) + 2 * 5);
}

/// TO:AUE p.99: a Mechanical Jump Booster gives 1 Ground MP and 1 Jumping MP, and no anti-'Mech attack in a turn the suits jumped with it.
#[test]
fn a_mechanical_booster_cannot_jump_into_an_attack() {
    let mut b = battle(vec![load(PHOENIX, "Red", "0304"), load(SPIDER, "Blue", "0304")], vec![]);
    assert_eq!((compute_walk_mp(&b.units[1]), b.units[1].base_jump_mp), (2, 1));
    b.units[1].move_mode = "Walk".into();
    assert!(anti_mech::number(&b, 1, 0, Assault::Swarm).is_some());
    b.units[1].move_mode = "Jump".into();
    assert!(anti_mech::number(&b, 1, 0, Assault::Swarm).is_none() && anti_mech::number(&b, 1, 0, Assault::Legs).is_none());
}

/// The boosters, partial wing and camo system are played, so a unit that carries one is not said to carry something idle.
#[test]
fn played_suit_gear_is_not_called_idle() {
    for text in [ELEMENTAL_II, SPIDER] {
        let mut notes = String::new();
        parse_unit(EquipmentDb::shared(), text, &mut notes).unwrap();
        assert!(!notes.contains("Booster"), "{notes}");
    }
}

/// TW p.228: a suit's ECM covers its own hex only, and improved sensors are an active probe of 2 hexes.
#[test]
fn a_suits_ecm_and_sensors() {
    let mut units = vec![load(PHOENIX, "Red", "0304"), load(PHOENIX, "Red", "0305"), load(LEONIDAS, "Blue", "0304")];
    units[0].hex = Some("0304".into());
    let mut b = battle(units, vec![]);
    for u in 0..3 {
        btsim_core::electronics::attach(&mut b, u);
    }
    assert_eq!(btsim_core::electronics::field_radius(&b.units[2]), 0);
    assert!(btsim_core::electronics::angel_field(&b.units[2]));
    assert!(btsim_core::electronics::in_field_hostile_to(&b, 0, 0, true), "the enemy in its hex");
    assert!(!btsim_core::electronics::in_field_hostile_to(&b, 1, 1, false), "and not the one next door");
    assert_eq!(btsim_core::smoke::probe(&b.units[2]), Some((2, false)));
}

/// TO:AUE p.110: a squad's C3 is a Slave's (or C3i), and a squad of fewer than three troopers loses it.
#[test]
fn a_squads_c3() {
    use btsim_core::c3::{kind_of, Kind};
    let mut b = battle(vec![load(FENRIR, "Red", "0303"), load(KOBOLD, "Red", "0304")], vec![]);
    assert_eq!(kind_of(&b, 0), Some(Kind::Slave { boosted: false }));
    assert_eq!(kind_of(&b, 1), Some(Kind::C3i));
    let suits: Vec<String> = b.units[0].locations.keys().cloned().collect();
    for suit in &suits[2..] {
        let l = b.units[0].locations.get_mut(suit).unwrap();
        (l.destroyed, l.structure) = (true, btsim_core::pyfmt::Num::I(0));
    }
    assert_eq!(btsim_core::infantry::alive(&b.units[0]), 2);
    assert_eq!(kind_of(&b, 0), None);
}

/// TM p.260: a Modular Equipment Adaptor only holds manipulators, which the file lists for themselves: no effect of its own.
#[test]
fn a_modular_equipment_adaptor_is_harmless() {
    let mut notes = String::new();
    parse_unit(EquipmentDb::shared(), &SPIDER.replace("BAArmoredGlove:RA", "BAArmoredGlove:RA\nBAMEA:LA"), &mut notes).unwrap();
    assert!(notes.contains("BAMEA") && !notes.contains("yet"), "{notes}");
}

/// TW p.229: a pop-up mine's number is 8 (not the Gunnery Skill), it goes under a 'Mech or vehicle in the suits' own hex, and replaces the other weapons.
#[test]
fn a_pop_up_mine() {
    let b = battle(vec![load(PHOENIX, "Red", "0304"), load(SLOTH, "Blue", "0304"), load(PLATOON, "Red", "0304"), load(PHOENIX, "Red", "0305")], vec![]);
    let m = &b.units[1];
    let mine = (0..m.items.len()).find(|i| m.items[*i].name == "Pop-Up Mine").unwrap();
    let barred = |t| btsim_core::infantry_fire::mines_barred(&b, 1, t);
    assert!(barred(0).is_empty());
    assert_eq!((barred(2), barred(3)), (vec![mine], vec![mine]), "not against infantry, nor the next hex");
    assert_eq!(m.gunnery + btsim_core::infantry_fire::mine_number(m, mine), 8);
    let mut chosen: Vec<usize> = (0..m.items.len()).filter(|i| m.items[*i].category.as_deref() == Some("weapon")).collect();
    btsim_core::infantry_fire::one_crew(m, &mut chosen, &mut |w| if w == mine { 100.0 } else { 1.0 });
    assert_eq!(chosen, vec![mine]);
    // four suits with a mine each; sending two leaves two
    let mut b = b;
    b.units[1].side_name = Some("Blue".into());
    b.player.unit_mut("Blue").shots.insert(mine, 2);
    assert_eq!(btsim_core::infantry_fire::fire(&mut b, 1, mine), "2 mines up, 2 left");
    let g = b.units[1].infantry().unwrap().gun(mine).unwrap();
    assert_eq!(btsim_core::infantry::mines_ready(&b.units[1], g), 2);
}

/// TO:AUE p.137: battle armor lays a mine only on a turn it jumped, and one trooper a turn.
#[test]
fn suits_lay_mines_when_they_jump() {
    let mut b = battle(vec![load(FA_SHIH, "Red", "0303")], vec![]);
    assert!(btsim_core::mine_dispenser::ready(&b, 0).is_empty(), "it has not jumped");
    (b.units[0].move_mode, b.units[0].mp_spent) = ("Jump".into(), 3);
    let ready = btsim_core::mine_dispenser::ready(&b, 0);
    assert_eq!(ready.len(), 4, "any one of the four troopers may lay");
    btsim_core::mine_dispenser::lay(&mut b, 0, ready[0], "0303");
    assert_eq!(b.minefields.iter().map(|f| f.clusters).sum::<i64>(), 2, "10 damage a shot");
}

/// TW p.229 through the to-hit and damage code: 8 against a standing 'Mech in the open, then 4 damage a mine to the centre torso.
#[test]
fn a_pop_up_mine_hits_the_centre_torso() {
    use btsim_core::attack_resolution::{weapon_attack_tns, DeclaredAttack};
    // a cluster roll of 12 (all four mines), then nothing but 2s for the critical hit rolls
    let mut dice = vec![('r', 0, 12)];
    dice.extend([('r', 0, 2); 12]);
    let mut b = battle(vec![load(PHOENIX, "Red", "0304"), load(SLOTH, "Blue", "0304")], dice);
    let mine = (0..b.units[1].items.len()).find(|i| b.units[1].items[*i].name == "Pop-Up Mine").unwrap();
    b.units[1].move_mode = "Walk".into();
    let (tns, _, _) = weapon_attack_tns(&mut b, 1, 0, &[mine], false).expect("a number");
    assert_eq!(tns, vec![(mine, 8)]);
    let health = |b: &Battle| {
        let l = &b.units[0].locations["Center Torso"];
        l.armor.f() + l.structure.f()
    };
    let before = health(&b);
    btsim_core::infantry_fire::fire(&mut b, 1, mine);
    let attack = DeclaredAttack { weapon: mine, target: 0, tn: 8, roll: 12, hit: true, side: "front".into(), aimed_at: None, cover: btsim_core::attack_resolution::Cover::No, ams: None, apds: None, screen: 0, fire: None, pod_value: 0.0 };
    btsim_core::infantry_fire::volley(&mut b, 1, 0, &attack);
    assert_eq!(before - health(&b), 16.0);
    assert_eq!(b.units[1].infantry().unwrap().guns.iter().find(|g| g.item == mine).unwrap().shots, Some(0), "one use");
}

/// TW p.228: a bomb rack drops on the hex below on the Gunnery Skill alone, from one level up; 2 damage a trooper on everything there.
#[test]
fn a_bomb_rack() {
    use btsim_core::infantry_fire::{bombs_barred, drop_bomb, flat_number};
    let mut b = battle(vec![load(PHOENIX, "Red", "0304"), load(SYLPH, "Blue", "0304")], { let mut d = vec![('p', 6, 1)]; d.extend([('r', 0, 7); 4]); d });
    let bomb = (0..b.units[1].items.len()).find(|i| b.units[1].items[*i].name == "Bomb Rack").unwrap();
    assert_eq!(flat_number(&b.units[1], bomb), Some(b.units[1].gunnery));
    btsim_core::flight::ready(&b.board.clone(), &mut b.units);
    assert_eq!(bombs_barred(&b, 1, 0), vec![bomb], "it starts too high");
    let ground = b.board.hexes["0304"].level;
    b.units[1].infantry_mut().unwrap().craft.as_mut().unwrap().at = Some(ground + 1);
    assert!(bombs_barred(&b, 1, 0).is_empty());
    let armor = |b: &Battle| b.units[0].locations.values().map(|l| l.armor.f() + l.structure.f()).sum::<f64>();
    let before = armor(&b);
    drop_bomb(&mut b, 1, bomb, true);
    assert_eq!(before - armor(&b), 2.0 * b.units[1].infantry().unwrap().strength as f64);
}

/// IO pp.91-92: a suit squad's APDS covers a friend within 3 hexes, once a turn.
#[test]
fn a_battle_armor_apds() {
    use btsim_core::attack_resolution::{DeclaredAttack, Cover};
    let mut b = battle(vec![load(PHOENIX, "Red", "0304"), load(AEGIS, "Red", "0306"), load(SLOTH, "Blue", "0310"), load(HAWK_X2, "Blue", "0310")], vec![]);
    b.units[1].ams_used = Some(serde_json::json!({}));
    assert!(b.units[1].items.iter().any(|i| i.name == "BA APDS"));
    let w = (0..b.units[3].items.len()).find(|i| b.units[3].items[*i].damage_type.as_deref() == Some("Missile")).expect("missiles");
    let mut attack = [DeclaredAttack { weapon: w, target: 0, tn: 7, roll: 12, hit: true, side: "front".into(), aimed_at: None, cover: Cover::No, ams: None, apds: None, screen: 0, fire: None, pod_value: 0.0 }];
    btsim_core::ams::engage(&mut b, 0, 3, &mut attack, &mut Default::default());
    assert_eq!(attack[0].screen, -2, "two hexes away");
    attack[0].screen = 0;
    btsim_core::ams::engage(&mut b, 0, 3, &mut attack, &mut Default::default());
    assert_eq!(attack[0].screen, 0, "once a turn");
}

/// TO:AUE p.98: the booster gives a swimming suit 1 Jumping MP on land too.
#[test]
fn a_sea_suits_booster() {
    assert_eq!(load(SEA_FOX, "Red", "0303").base_jump_mp, 1);
}

/// IO p.66: two clamped ProtoMechs ride a 'Mech, which carries their weight as cargo (TW p.261); a hit where one rides is shared and it comes off.
#[test]
fn protomechs_ride_a_mech() {
    use btsim_core::carriers::{load_at_start, of, riders, shield_hit};
    use btsim_core::mech_state::{compute_jump_mp, compute_walk_mp, DamageType};
    let mut units = vec![load(PHOENIX, "Red", "0304"), load(CENTAUR, "Red", "0305"), load(CENTAUR, "Red", "0306"), load(CENTAUR, "Red", "0307")];
    for (i, u) in units.iter_mut().enumerate() {
        u.side_name = Some(format!("Red {}", i + 1));
        u.starts_with = (i > 0).then(|| "Red 1".to_string());
    }
    let mut b = battle(units, vec![('r', 0, 7); 4]);
    let walk = compute_walk_mp(&b.units[0]);
    load_at_start(&mut b);
    assert_eq!(riders(&b, 0), vec![1, 2], "two places");
    assert_eq!(compute_walk_mp(&b.units[0]), (walk - 3).max(walk / 2), "10 tons on a 'Mech of 50");
    assert_eq!(compute_jump_mp(&b.units[0]), 0);
    let hp = |b: &Battle, u: usize| b.units[u].locations.values().map(|l| l.armor.f() + l.structure.f()).sum::<f64>();
    let before = hp(&b, 1);
    let left = shield_hit(&mut b, 0, "Center Torso", false, 5, DamageType::Ballistic);
    assert_eq!(left, 2, "half, rounded down, to the 'Mech");
    assert!(hp(&b, 1) < before);
    assert!(of(&b.units[1]).is_none() && of(&b.units[2]).is_some(), "the one hit comes off, the one behind stays");
}

/// TW p.214: an Inner Sphere squad with missiles on the body drops them to jump again.
#[test]
fn missile_launchers_can_be_jettisoned() {
    use btsim_core::infantry::{jettison, may_jettison, may_jump};
    let suits = load(include_str!("vehicles/is_body_missiles.blk"), "Blue", "0306");
    let mut b = battle(vec![load(PHOENIX, "Red", "0303"), suits], vec![]);
    assert!(!may_jump(b.units[1].infantry().unwrap()) && may_jettison(&b.units[1]));
    jettison(&mut b, 1);
    assert!(may_jump(b.units[1].infantry().unwrap()) && !may_jettison(&b.units[1]));
}

/// TO:AR pp.176-177: a vibrabomb answers to a 'Mech's weight, from farther off the heavier it is; command mines wait, then go off when told.
#[test]
fn vibrabombs_and_command_mines() {
    use btsim_core::hex_munitions::{detonate, lay_field, may_detonate, trigger};
    let mut b = battle(vec![load(PHOENIX, "Red", "0305"), load(FA_SHIH, "Blue", "0503")], vec![('r', 0, 7); 60]);
    b.units[0].mass = Some(50);
    lay_field(&mut b, "0303", "Blue", 2, "vibrabomb_70", 0);
    trigger(&mut b, 0, "0305");
    assert_eq!(b.minefields[0].clusters, 2, "too light");
    b.minefields.clear();
    lay_field(&mut b, "0303", "Blue", 2, "vibrabomb_30", 0);
    trigger(&mut b, 0, "0305");
    assert_eq!(b.minefields[0].clusters, 1, "20 t over: it goes off two hexes away");
    b.minefields.clear();
    lay_field(&mut b, "0305", "Blue", 4, "command", 3);
    assert!(may_detonate(&mut b, "Blue", 2, None).is_empty(), "still arming");
    assert_eq!(may_detonate(&mut b, "Blue", 3, None), vec!["0305".to_string()]);
    let armor = |b: &Battle| b.units[0].locations.values().map(|l| l.armor.f()).sum::<f64>();
    let before = armor(&b);
    detonate(&mut b, "Blue", "0305", None);
    assert!(armor(&b) < before && b.minefields[0].clusters == 3);
}

/// TW pp.131, 140: a bulldozer blade halves what a charge gives back; a front rock cutter may be charged with instead of ramming.
#[test]
fn work_gear_in_a_charge() {
    use btsim_core::charge::{front_tool, work_gear};
    let cutter = load(include_str!("vehicles/rock_cutter.blk"), "Red", "0303");
    let dozer = load(include_str!("vehicles/bombduster.blk"), "Blue", "0306");
    assert_eq!(front_tool(&cutter), Some(("rock cutter", 2, 5)));
    assert!(front_tool(&dozer).is_none() && work_gear(&dozer, "BULLDOZER").next().is_some());
}

/// TO:AR pp.149-153, TO:AUE pp.96-97: the four cruise missiles, the Long Tom and the battle armor tube gun are artillery, each with its own blast.
#[test]
fn more_artillery() {
    use btsim_core::weapon_profiles::{artillery_of, far_rings, is_cruise};
    assert_eq!(artillery_of("ISCRUISEMISSILE120"), Some("CM120"));
    assert_eq!(artillery_of("ISCRUISEMISSILE50AMMO"), None);
    assert_eq!(artillery_of("ISLONGTOM"), Some("LONGTOM"));
    assert_eq!(artillery_of("ISLONGTOMCANNON"), None);
    assert_eq!(artillery_of("TUBEARTILLERYBA"), Some("BATUBE"));
    assert_eq!(far_rings("CM90"), &[40, 15]);
    assert!(is_cruise("CM50") && !is_cruise("LONGTOM"));
    let kalki = load(include_str!("vehicles/kalki.blk"), "Red", "0303");
    assert!(kalki.items.iter().any(|i| i.name.contains("CruiseMissile50")));
    let squad = load(include_str!("vehicles/centaur_ba.blk"), "Blue", "0306");
    let tube = squad.infantry().unwrap().guns.iter().find(|g| squad.items[g.item].name.starts_with("Tube Artillery")).expect("the tube gun");
    assert_eq!(tube.shots, Some(8));
}

/// A cruise missile is a distant shot at a hex (TO:AR p.153), rolled on +7; a Cruise Missile/90's blast reaches three hexes (p.152).
#[test]
fn a_cruise_missile_flies_and_bursts_wide() {
    use btsim_core::hex_attack;
    let mut hexes = serde_json::Map::new();
    for x in 1..=9 {
        for y in 1..=30 {
            hexes.insert(format!("{x:02}{y:02}"), serde_json::json!({"level": 0, "features": {}, "impassable": false}));
        }
    }
    let mut b = battle(vec![load(include_str!("vehicles/kalki.blk"), "Red", "0302"), load(PLATOON, "Blue", "0325")], vec![('r', 0, 12); 40]);
    b.board = Board::from_json(&serde_json::json!({"width": 9, "height": 30, "hexes": hexes}));
    b.units[0].facing = "S".into();
    let w = (0..b.units[0].items.len()).find(|&w| b.units[0].items[w].name.contains("CruiseMissile50")).unwrap();
    let ctx = hex_attack::prepare(&mut b, 0, "0325", false).unwrap();
    let round = hex_attack::rounds(&mut b, 0, w).into_iter().next().expect("a round");
    let tn = hex_attack::weapon_tn(&mut b, &ctx, w, &round).expect("in range");
    assert_eq!(tn, b.units[0].gunnery + 7 + b.units[0].heat_fire_modifier);
    let near = hex_attack::prepare(&mut b, 0, "0312", false).unwrap();
    assert!(hex_attack::weapon_tn(&mut b, &near, w, &round).is_err(), "no close shot");
    // the blast, three hexes out
    let suits = btsim_core::infantry_fire::life(&b.units[1]);
    b.blast_far = btsim_core::weapon_profiles::far_rings("CM90");
    let at = |l: &str| btsim_core::hex_geometry::parse_hex_label(l).unwrap();
    btsim_core::artillery::area_strike(&mut b, 0, at("0302"), at("0322"), 90, 65, None);
    assert!(btsim_core::infantry_fire::life(&b.units[1]) < suits, "three hexes from the impact");
}

/// TO:AUE p.153: minesweeping engineers clear a field on 9+ in place of firing. IO pp.80-84: toxin effusers, enhanced prosthetics.
#[test]
fn infantry_specialists() {
    let sweepers = load(include_str!("vehicles/sweepers.blk"), "Red", "0303");
    assert!(sweepers.infantry().unwrap().has("sweeper"));
    let limbs = load(include_str!("vehicles/limbs.blk"), "Blue", "0306");
    let d = limbs.infantry().unwrap();
    assert!(d.has("grapple") && d.has("suicide") && (d.limbs() - 0.02).abs() < 1e-9);
    let gas = load(include_str!("vehicles/effusers.blk"), "Red", "0307");
    assert!(gas.infantry().unwrap().has("toxin") && gas.infantry().unwrap().has("pheromone"));
    let mut b = battle(vec![sweepers, limbs], vec![('r', 0, 9)]);
    btsim_core::hex_munitions::lay_minefield(&mut b, "0303", "Blue", 2);
    let (_, barred, _) = btsim_core::infantry_fire::conditions(&b, 0).unwrap();
    assert!(!barred.is_empty(), "it works on the mines instead of firing");
    btsim_core::infantry_fire::end_turn(&mut b, 0);
    assert!(b.minefields.is_empty(), "{}", b.log.lines.join("\n"));
}

/// IO pp.64-65: a discharge empties the capacitors for 6 turns, with the energy weapons dead meanwhile.
#[test]
fn electric_discharge_armor() {
    let proto = load(include_str!("vehicles/basilisk_edp.blk"), "Red", "0303");
    let mut b = battle(vec![proto, load(VEDETTE, "Blue", "0303")], vec![('r', 0, 7); 4]);
    assert!(b.units[0].proto().unwrap().edp);
    btsim_core::proto::discharge(&mut b, 0, 1);
    assert_eq!(b.units[0].proto().unwrap().charging, 6);
    for _ in 0..6 {
        btsim_core::proto::end_turn(&mut b, 0);
    }
    assert_eq!(b.units[0].proto().unwrap().charging, 0);
}

/// IO pp.99-100: a glider flies, is +1 to hit, and comes down once it has less than 4 MP.
#[test]
fn glider_protomech() {
    let mut glider = load(include_str!("vehicles/svartalfa.blk"), "Red", "0303");
    let mut b = {
        let board_units = vec![glider.clone(), load(VEDETTE, "Blue", "0306")];
        let b = battle(board_units, vec![('r', 0, 3); 8]);
        b
    };
    btsim_core::flight::ready(&b.board, &mut b.units);
    assert!(b.units[0].airborne().is_some(), "it flies");
    let level = b.units[0].airborne().unwrap();
    assert!(level > 0);
    b.units[0].base_walk_mp = 3;
    btsim_core::proto::stall(&mut b, 0);
    assert!(b.units[0].airborne().is_none(), "{}", b.log.lines.join("\n"));
    assert_eq!(b.units[0].base_walk_mp, 1);
    glider.base_walk_mp = 1;
}
