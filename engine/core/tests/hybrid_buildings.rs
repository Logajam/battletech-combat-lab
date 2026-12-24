//! HYBRID_BUILDINGS (`hybrid_buildings.rs`), the house rule: buildings for every unit. What each test expects was worked out from the page it names
//! (TW: Total Warfare; Core: the Core Rulebook) or from the owner's own words before the code was run. Dice are taped, as in core_buildings.rs.
use btsim_core::attack_resolution::{resolve_one_attack, Cover, DeclaredAttack};
use btsim_core::battle::{Battle, TapeDice};
use btsim_core::board_parser::Board;
use btsim_core::buildings;
use btsim_core::hex_geometry::parse_hex_label;
use btsim_core::hybrid_buildings as hybrid;
use btsim_core::los::{Height, Rides};
use btsim_core::move_options::{movement_options, PathNotes};
use btsim_core::scenario::{Scenario, SetupPaths};
use serde_json::json;
use std::path::PathBuf;

type Kind = (i64, i64); // the map file's Total Warfare type and Construction Factor
const CIVILIAN: Kind = (1, 15);
const LIGHT: Kind = (1, 40);
const MEDIUM: Kind = (2, 55);
const HEAVY: Kind = (3, 90);
const HARDENED: Kind = (4, 120);

fn board(special: &[(&str, Kind, i64)]) -> Board {
    let mut hexes = serde_json::Map::new();
    for x in 1..=11 {
        for y in 1..=11 {
            hexes.insert(format!("{:02}{:02}", x, y), json!({"level": 0, "impassable": false, "features": {}}));
        }
    }
    for (l, (kind, cf), levels) in special {
        let f = json!({"building": [kind.to_string()], "bldg_cf": [cf.to_string()], "bldg_elev": [levels.to_string()]});
        hexes.insert(l.to_string(), json!({"level": 0, "impassable": false, "features": f}));
    }
    let mut b = Board::from_json(&json!({"width": 11, "height": 11, "hexes": hexes}));
    btsim_core::terrain_rules::prepare_board(&mut b, true, true).unwrap();
    buildings::prepare(&mut b, "strength");
    b
}

const GRIFFIN: &str = "Griffin GRF-1N.mtf"; // 55 tons, medium; PPC in the right arm
const TANK: &str = include_str!("vehicles/vedette.blk"); // 50 tons, medium: Cruise 5
const HEAVY_TANK: &str = include_str!("vehicles/demolisher2.blk"); // 80 tons, assault
const PLATOON: &str = include_str!("vehicles/law_platoon.blk"); // 28 on foot, 1 MP
const SUITS: &str = include_str!("vehicles/purifier_narc.blk");
const PROTO: &str = include_str!("vehicles/centaur.blk");

/// Two sides on `brd`: each a 'Mech, or the unit of a .blk file, at its hex, facing north.
fn duel(a: (&str, &str), d: (&str, &str), brd: Board, rolls: &[i64]) -> Battle {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let settings = json!({"MECH_RED_MTF": GRIFFIN, "MECH_BLUE_MTF": GRIFFIN, "DEPLOYMENT": "fixed_hexes", "HYBRID_BUILDINGS": true});
    let mut b = Scenario::from_settings(&settings, &SetupPaths::at(&root)).unwrap().battle(Box::new(TapeDice::new(vec![])));
    b.board = brd;
    b.board_changed();
    for (u, x) in [a, d].iter().enumerate() {
        assert!(b.units[u].indoors, "the switch reaches every unit");
        if x.0 != GRIFFIN {
            let (db, mut out) = (btsim_core::equipment::EquipmentDb::shared(), String::new());
            let mut m = btsim_core::unit_kind::parse_unit(db, x.0, &mut out).unwrap();
            (m.side_name, m.team, m.indoors) = (b.units[u].side_name.clone(), b.units[u].team.clone(), true);
            if x.0 == PLATOON {
                m.infantry_mut().unwrap().divisor = 1.0; // (its armor kit out of the reckoning)
            }
            b.units[u] = m;
        }
        b.units[u].hex = Some(x.1.to_string());
        b.units[u].facing = "N".into();
    }
    tape(&mut b, rolls);
    b
}
fn tape(b: &mut Battle, rolls: &[i64]) {
    *b.dice.borrow_mut() = Box::new(TapeDice::new(rolls.iter().map(|r| ('r', 0, *r)).collect()));
}
fn any_dice(b: &mut Battle) {
    *b.dice.borrow_mut() = Box::new(btsim_core::dice::PcgDice::new(7));
}
fn used(b: &Battle) -> usize {
    b.dice.borrow().used()
}
fn xy(l: &str) -> (i64, i64) {
    parse_hex_label(l).unwrap()
}
fn cost(b: &Battle, u: usize, l: &str, jump: bool) -> Option<i64> {
    movement_options(b, u, None, None, true, &mut PathNotes::default()).iter().filter(|k| (k.0, k.1) == xy(l) && (k.4 == "Jump") == jump).map(|k| k.5).min()
}
fn men(b: &Battle, u: usize) -> i64 {
    btsim_core::infantry::alive(&b.units[u])
}
fn log_has(b: &Battle, words: &str) -> bool {
    b.log.lines.iter().any(|l| l.contains(words))
}
fn wheeled(t: &str, by: &str) -> String {
    t.replace('\r', "").replace("Tracked", by)
}

// ---- the switch -------------------------------------------------------------------------------------------------------

/// "Turning on one turns off the other": a setup that has both plays the hybrid, and without either nothing has an inside.
/// TO:AUE p.123: field guns do not fire into their own hex, and the roof and the floors of a building are one hex (the owner, 2026-12-23). Found in a battle: a
/// platoon inside shot its Ultra AC/10 at the men on its roof. Its own weapons may, and the guns may from the hex next door.
#[test]
fn field_guns_do_not_fire_at_the_roof_above_them() {
    const GUNS: &str = include_str!("vehicles/field_guns_uac10.blk");
    for (at, guns) in [("0504", false), ("0504i", false), ("0505", true)] {
        let mut b = duel((GUNS, "0504i"), (PLATOON, at), board(&[("0504", HEAVY, 1)]), &[]);
        let all: Vec<usize> = (0..b.units[0].items.len()).collect();
        let (tns, _, _) = btsim_core::attack_resolution::weapon_attack_tns_by(&mut b, 0, 1, &all, false, None).expect("a line of sight");
        let pieces: Vec<usize> = b.units[0].infantry().unwrap().pieces.iter().map(|p| p.item).collect();
        assert_eq!(tns.iter().any(|t| pieces.contains(&t.0)), guns, "{at}: {tns:?}");
        assert!(tns.iter().any(|t| !pieces.contains(&t.0)) || guns, "{at}: their own weapons");
        assert_eq!(btsim_core::infantry_fire::barred(&b, 0, at).is_empty(), guns, "{at}");
    }
}

#[test]
fn the_switch() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    for (core, hybrid, inside, others) in [(false, false, false, false), (true, false, true, false), (false, true, true, true), (true, true, true, true)] {
        let s = json!({"MECH_RED_MTF": GRIFFIN, "MECH_BLUE_MTF": GRIFFIN, "DEPLOYMENT": "fixed_hexes", "DEFAULT_BOARD_PATH": "16x17_Military_Base_1.board", "CORE_BUILDINGS": core, "HYBRID_BUILDINGS": hybrid});
        let b = Scenario::from_settings(&s, &SetupPaths::at(&root)).unwrap().battle(Box::new(TapeDice::new(vec![])));
        assert_eq!((b.board.interiors, b.units[0].indoors), (inside, others), "Core {core}, hybrid {hybrid}");
    }
}

// ---- vehicles ----------------------------------------------------------------------------------------------------------

/// The owner, 2026-12-23: Core's weight class limit for tanks. The medium Vedette (1 MP for the hex, 1 for the door) forces light and medium
/// buildings; the assault Demolisher all four. Nothing on wheels or tracks gets on a roof, nothing that flies goes in (TW p.167).
#[test]
fn a_tank_goes_in_as_far_as_its_weight_class() {
    for (kind, medium, assault) in [(CIVILIAN, true, true), (LIGHT, true, true), (MEDIUM, true, true), (HEAVY, false, true), (HARDENED, false, true)] {
        let brd = || board(&[("0504", kind, 2)]);
        for (unit, may) in [(TANK, medium), (HEAVY_TANK, assault)] {
            let b = duel((unit, "0505"), (GRIFFIN, "1111"), brd(), &[]);
            assert_eq!(cost(&b, 0, "0504i", false), may.then_some(2), "{kind:?}");
            assert_eq!(cost(&b, 0, "0504", false), None, "the roof");
        }
        for motive in ["Hover", "WiGE"] {
            let b = duel((&wheeled(TANK, motive), "0505"), (GRIFFIN, "1111"), brd(), &[]);
            assert_eq!(cost(&b, 0, "0504i", false).is_some(), medium && motive == "Hover", "{motive} {kind:?}");
        }
    }
}

/// Core p.132 with TW p.168's price: a Driving Skill Roll at +1 (5 + 1 = 6). Made, it is inside. Failed: motive damage (a 5 or less does nothing) and a
/// Destroy Check (light: 7), and a collapse stops it under the levels above it: 3 levels less its own 1, 4 a level.
#[test]
fn a_tank_forces_its_way_in() {
    let start = |rolls: &[i64]| duel((TANK, "0505"), (GRIFFIN, "1111"), board(&[("0504", LIGHT, 3)]), rolls);
    let mut b = start(&[6]);
    assert_eq!((buildings::stepped(&mut b, 0, "0504i", "N", false), used(&b)), (None, 1));
    let mut b = start(&[5, 4, 6]);
    assert_eq!((buildings::stepped(&mut b, 0, "0504i", "N", false), used(&b)), (None, 3), "the building stands, the tank drives on");
    let mut b = start(&[5, 4, 7, 7, 7]);
    assert!(buildings::stepped(&mut b, 0, "0504i", "N", false).is_some());
    assert!(log_has(&b, "under 2 levels of it: 8 damage"));
    assert_eq!((b.units[0].hex.as_deref(), b.board.hexes["0504"].building), (Some("0504"), false));
}

#[test]
fn a_tank_flattens_a_civilian_building_and_men_and_protos_do_not() {
    for (unit, stands) in [(TANK, false), (PLATOON, true), (PROTO, true)] {
        let mut b = duel((unit, "0505"), (GRIFFIN, "1111"), board(&[("0504", CIVILIAN, 2)]), &[]);
        buildings::stepped(&mut b, 0, "0504i", "N", false);
        assert_eq!((b.board.hexes["0504"].building, used(&b)), (stands, 0));
    }
}

/// The owner, 2026-12-23: a WiGE over a building counts as a light unit and keeps its 1 level above it; only a civilian building falls.
#[test]
fn a_wige_crosses_low_buildings() {
    let wige = wheeled(TANK, "WiGE");
    let mut b = duel((&wige, "0508"), (GRIFFIN, "1111"), board(&[("0505", LIGHT, 1), ("0605", LIGHT, 1), ("0405", LIGHT, 1), ("0805", LIGHT, 2)]), &[]);
    assert!(btsim_core::terrain_rules::step_cost(b.board.hexes.get("0506"), &b.board.hexes["0505"], btsim_core::mech_state::ground_limit(&b.units[0]), false).is_some(), "one level up");
    assert!(btsim_core::terrain_rules::step_cost(b.board.hexes.get("0806"), &b.board.hexes["0805"], btsim_core::mech_state::ground_limit(&b.units[0]), false).is_none(), "two levels up");
    b.units[0].hex = Some("0505".into());
    assert_eq!((buildings::stepped(&mut b, 0, "0505", "N", false), used(&b)), (None, 0));
    assert!(b.board.hexes["0505"].building);
}

// ---- infantry on foot, floors ------------------------------------------------------------------------------------------

/// TW p.168: 1 MP into any building, with no roll and no weight limit; a ProtoMech pays 2. A wall is closed to them.
#[test]
fn men_walk_into_any_building() {
    for kind in [CIVILIAN, LIGHT, MEDIUM, HEAVY, HARDENED] {
        let b = duel((PLATOON, "0505"), (PROTO, "0605"), board(&[("0504", kind, 2), ("0604", kind, 2)]), &[]);
        assert_eq!((cost(&b, 0, "0504i", false), cost(&b, 1, "0604i", false)), (Some(1), Some(2)), "{kind:?}");
        assert_eq!(cost(&b, 0, "0504", false), None, "the roof is reached from inside");
    }
    let b = duel((PLATOON, "0505"), (GRIFFIN, "1111"), board(&[("0504", (5, 120), 2)]), &[]);
    assert_eq!(cost(&b, 0, "0504i", false), None);
}

/// The way out of an upper floor is by the ground, 1 MP a floor; staying where it is costs nothing.
#[test]
fn from_an_upper_floor_the_way_out_is_down() {
    let mut b = duel((SUITS, "0504i"), (GRIFFIN, "1111"), board(&[("0504", HEAVY, 4)]), &[]);
    b.units[0].infantry_mut().unwrap().walk = 3;
    assert_eq!(cost(&b, 0, "0503", false), Some(1));
    b.units[0].floor = 2;
    assert_eq!((cost(&b, 0, "0503", false), cost(&b, 0, "0504i", false)), (Some(3), Some(0)));
    b.units[0].floor = 3;
    assert_eq!(cost(&b, 0, "0503", false), None);
}

/// A floor is a height: what stands in the way of the ground floor does not hide the fourth.
#[test]
fn a_higher_floor_sees_over_a_hill() {
    let brd = board(&[("0508", HEAVY, 5), ("0505", HEAVY, 2)]);
    let man = |f: i64| Height { rides: Rides::Floor(f), ..btsim_core::unit_kind::VEHICLE_HEIGHT };
    let mech = btsim_core::los::mech_height(false, false);
    let sees = |f: i64| btsim_core::los::trace_los_path(xy("0508i"), xy("0502"), &brd, man(f), mech).unwrap().result.los;
    assert_eq!([0, 1, 4].map(sees), [false, false, true]);
}

/// TW p.175: within one building +1 for each floor of difference, no sight past two floors between; +2 besides at whoever is inside (the owner,
/// 2026-12-23), and nothing for the walls at whoever is on the roof.
#[test]
fn shots_between_floors() {
    let brd = board(&[("0504", HEAVY, 6)]);
    let man = |f: i64| Height { rides: Rides::Floor(f), ..btsim_core::unit_kind::VEHICLE_HEIGHT };
    let at = |a: &str, fa: i64, t: &str, ft: i64| {
        let r = btsim_core::los::trace_los_path(xy(a), xy(t), &brd, man(fa), man(ft)).unwrap().result;
        r.los.then_some(r.modifier)
    };
    assert_eq!([0, 1, 2, 3, 4].map(|f| at("0504i", 0, "0504i", f)), [Some(2), Some(3), Some(4), Some(5), None]);
    assert_eq!(at("0504i", 5, "0504", 0), Some(1), "from the top floor at the roof");
    assert_eq!(at("0504", 0, "0504i", 5), Some(3), "and back");
}

/// "Non infantry units can not shoot into their own hexes" (the owner, 2026-12-23): not at the roof over them, nor at men on any floor.
#[test]
fn a_mech_has_no_shot_into_its_own_building() {
    for (at, floor) in [("0504i", 0), ("0504i", 2), ("0504", 0)] {
        let mut b = duel((GRIFFIN, "0504i"), (PLATOON, at), board(&[("0504", HEAVY, 4)]), &[]);
        b.units[1].floor = floor;
        assert!(hybrid::own_hex(&b, 0, 1) && !hybrid::own_hex(&b, 1, 0), "{at} {floor}: the men may shoot");
    }
}

/// The owner, 2026-12-23: a kick or stomp at infantry only on the ground floor; from outside the building not at all (TW p.171).
#[test]
fn a_mech_kicks_men_on_the_ground_floor_only() {
    let mut b = duel((GRIFFIN, "0504i"), (PLATOON, "0504i"), board(&[("0504", HEAVY, 4)]), &[]);
    assert!(btsim_core::hex_share::may_kick_here(&b, 0, 1));
    b.units[1].floor = 1;
    assert!(!btsim_core::hex_share::may_kick_here(&b, 0, 1));
    b.units[1].floor = 0;
    b.units[0].hex = Some("0505".into());
    assert!(btsim_core::hex_share::too_close(&b, 0, 1) || hybrid::out_of_reach(&b, 0, 1));
}

// ---- hits on infantry inside -------------------------------------------------------------------------------------------

/// TW p.172 (from outside) and p.175 (from inside the same building).
#[test]
fn what_the_walls_let_through() {
    assert_eq!([1, 2, 3, 4].map(|k| hybrid::share_of(k, false)), [0.75, 0.5, 0.25, 0.0]);
    assert_eq!([1, 2, 3, 4].map(|k| hybrid::share_of(k, true)), [1.0, 1.0, 0.75, 0.5]);
    assert_eq!([(10, 0.75), (10, 0.25), (1, 0.5), (10, 0.0)].map(|(d, s)| hybrid::through(d as f64, s)), [8, 3, 1, 0], "halves up");
}

fn hit(b: &mut Battle, a: usize, t: usize, weapon: &str) {
    let w = b.units[a].items.iter().position(|i| i.name.contains(weapon)).unwrap_or_else(|| panic!("{weapon}"));
    let attack = DeclaredAttack { weapon: w, target: t, tn: 7, roll: 12, hit: true, side: "front".into(), aimed_at: None, cover: Cover::No, ams: None, apds: None, screen: 0, fire: None, pod_value: 0.0 };
    resolve_one_attack(b, a, t, &attack);
}

/// A PPC (10) at a platoon in the open costs 1 trooper for each 10 points, and it is doubled there (TW pp.215-216). Behind a light building's walls
/// 8 of the 10 arrive: 1 trooper, no doubling. Behind hardened ones nothing does.
#[test]
fn a_ppc_at_a_platoon_inside() {
    for (at, kind, lost) in [("0503", LIGHT, 2), ("0504i", LIGHT, 1), ("0504i", HARDENED, 0)] {
        let mut b = duel((GRIFFIN, "0508"), (PLATOON, at), board(&[("0504", kind, 2)]), &[]);
        let had = men(&b, 1);
        hit(&mut b, 0, 1, "PPC");
        assert_eq!(had - men(&b, 1), lost, "{at} {kind:?}");
        buildings::end_of_phase(&mut b);
        assert!(b.board.hexes["0504"].building && used(&b) == 0, "the building takes nothing from a shot at the men in it");
    }
}

/// Battle armor: the whole attack is added up, the walls take their part, and the rest is dealt out by fives (TW p.172). 10 behind a medium building's
/// walls: one group of 5.
#[test]
fn a_ppc_at_battle_armor_inside() {
    let mut b = duel((GRIFFIN, "0508"), (SUITS, "0504i"), board(&[("0504", MEDIUM, 2)]), &[]);
    any_dice(&mut b);
    let life = |b: &Battle| btsim_core::unit_kind::life(&b.units[1]);
    let before = life(&b);
    hit(&mut b, 0, 1, "PPC");
    assert_eq!(before - life(&b), 5.0);
    assert!(log_has(&b, "10 damage in all, 5 through the walls"));
}

/// "Give it all to them.  But not doubled." (the owner, 2026-12-23): a trooper a point, whatever the walls.
#[test]
fn a_blast_on_men_inside() {
    for kind in [LIGHT, HARDENED] {
        let mut b = duel((GRIFFIN, "0508"), (PLATOON, "0504i"), board(&[("0504", kind, 2)]), &[]);
        let had = men(&b, 1);
        btsim_core::infantry_fire::blast(&mut b, 1, 10);
        assert_eq!(had - men(&b, 1), 10);
    }
    // half on the floors next to the one it bursts on, nothing beyond (TW p.173)
    let mut b = duel((GRIFFIN, "0508"), (PLATOON, "0504i"), board(&[("0504", HEAVY, 5)]), &[]);
    let at = |b: &mut Battle, f: i64| { b.units[1].floor = f; hybrid::blast_share(b, 1, 1, 15) };
    assert_eq!([0, 1, 2, 3].map(|f| at(&mut b, f)), [8, 15, 8, 0]);
}

/// "Let it be flattened, just to be consistent with rules." and "Let them hit." (the owner, 2026-12-23): any damage by infantry brings a civilian building
/// down, and at the others every trooper counts against the Threshold.
#[test]
fn men_shoot_at_a_building() {
    let b = duel((PLATOON, "0505"), (SUITS, "1111"), board(&[("0504", CIVILIAN, 1)]), &[]);
    let rifle = b.units[0].infantry().unwrap().guns[0].item;
    let all = btsim_core::infantry_fire::on_a_building(&b, 0, rifle).unwrap();
    assert!(all > 1, "{all}");
    let mut b = b;
    buildings::strike(&mut b, 0, "0504", 1);
    buildings::end_of_phase(&mut b);
    assert!(!b.board.hexes["0504"].building);
}

// ---- the building comes down ----------------------------------------------------------------------------------------------

/// The owner, 2026-12-23: Core's amount for each level above their floor, a trooper a point, and the fall. A heavy building (Threshold 14, 7 a level) of 4
/// levels: 3 levels on the ground floor, 21 of 28 men and no fall; 1 level on floor 2, 7 men and a fall of 2 levels (TW p.151: men on foot, 3D6).
#[test]
fn a_collapse_on_men_inside() {
    let start = |f: i64| {
        let mut b = duel((GRIFFIN, "1111"), (PLATOON, "0504i"), board(&[("0504", HEAVY, 4)]), &[]);
        b.units[1].floor = f;
        any_dice(&mut b);
        let had = men(&b, 1);
        buildings::collapse(&mut b, "0504");
        assert_eq!((b.units[1].hex.as_deref(), b.units[1].floor), (Some("0504"), 0));
        (had - men(&b, 1), log_has(&b, "falls 2 levels"))
    };
    assert_eq!(start(0), (21, false));
    let (lost, fell) = start(2);
    assert!(fell && (7 + 3..=7 + 18).contains(&lost), "{lost}");
}

/// Core p.146: a platoon inside a civilian building dies with it; battle armor takes 5 a level from 4 levels up, and nothing under that.
#[test]
fn a_civilian_building_falls_on_infantry() {
    for (unit, levels, dead, hurt) in [(PLATOON, 2, true, None), (SUITS, 3, false, Some(0.0)), (SUITS, 5, false, Some(20.0))] {
        let mut b = duel((GRIFFIN, "1111"), (unit, "0504i"), board(&[("0504", CIVILIAN, levels)]), &[]);
        any_dice(&mut b);
        let before = btsim_core::unit_kind::life(&b.units[1]);
        buildings::collapse(&mut b, "0504");
        assert_eq!(b.units[1].destroyed, dead);
        if let Some(h) = hurt {
            assert_eq!(before - btsim_core::unit_kind::life(&b.units[1]), h, "{levels} levels");
        }
    }
}

/// The owner, 2026-12-23: "add up the weight classes on the roof". Two medium 'Mechs... one roof holds one, so a tank set down beside it: medium (2) and
/// medium (2) on a heavy roof (3) are 1 too many, +2 on a check of 10; infantry weighs nothing.
#[test]
fn everybody_on_the_roof_counts() {
    for (beside, rolls) in [(TANK, 1), (PLATOON, 0)] {
        let mut b = duel((GRIFFIN, "0504"), (beside, "0504"), board(&[("0504", HEAVY, 2)]), if rolls == 1 { &[7] } else { &[] });
        buildings::arrived(&mut b, 0, "0504", true);
        assert_eq!((used(&b), b.board.hexes["0504"].building), (rolls, true), "7 + 2 is under 10");
    }
}

// ---- fire, jumps, saving ------------------------------------------------------------------------------------------------

/// TO:AR p.43: infantry in a burning building at the end of its move needs an 8 or is destroyed.
#[test]
fn men_in_a_burning_building() {
    for (roll, dead) in [(8, false), (7, true)] {
        let mut b = duel((GRIFFIN, "1111"), (PLATOON, "0504i"), board(&[("0504", HEAVY, 2)]), &[roll]);
        b.fires.insert("0504".into());
        hybrid::in_the_fire(&mut b, 1);
        assert_eq!((b.units[1].destroyed, used(&b)), (dead, 1));
    }
}

/// TW p.168: a jump goes in at any floor above the ground that the MP reach and the eye sees.
#[test]
fn suits_jump_in() {
    let mut b = duel((SUITS, "0506"), (GRIFFIN, "1111"), board(&[("0504", HEAVY, 4), ("0704", HEAVY, 1)]), &[]);
    b.units[0].infantry_mut().unwrap().burdened = false; // (the launcher on its body is empty)
    let jump = b.units[0].base_jump_mp;
    assert!(jump >= 2, "{jump}");
    assert!(cost(&b, 0, "0504i", true).is_some());
    assert_eq!(cost(&b, 0, "0704i", true), None, "a building of one level has no floor above the ground");
    assert_eq!(hybrid::jump_floor(&b, 0, 0, "0504i", jump), Some(jump.min(3)));
}

#[test]
fn a_floor_is_saved() {
    let mut b = duel((GRIFFIN, "1111"), (PLATOON, "0504i"), board(&[("0504", HEAVY, 4)]), &[]);
    b.units[1].attached = true;
    b.units[1].floor = 2;
    let names = |i: usize| ["Red", "Blue"][i].to_string();
    let back = btsim_core::mech_state::Mech::from_json(&b.units[1].to_json(&names), &|n: &str| (n == "Blue") as usize);
    assert_eq!((back.floor, back.indoors), (2, true));
}

/// Six others fit beside a 'Mech in a one-level building (the owner, 2026-12-23: "up to 6 other units"): here one more of each side.
#[test]
fn a_mech_and_men_share_a_building() {
    let mut b = duel((GRIFFIN, "0505"), (PLATOON, "0504i"), board(&[("0504", LIGHT, 1)]), &[]);
    b.units[1].team = b.units[0].team.clone();
    assert!(!btsim_core::hex_share::full_labels(&mut b, 0).contains(&"0504i".to_string()));
}

/// As a push (the owner took the suggestion, 2026-12-23; Core p.133): it is inside, and the building has a Destroy Check at once (heavy: 10).
#[test]
fn a_skid_ends_inside() {
    for (roll, stands) in [(9, true), (10, false)] {
        let mut b = duel((TANK, "0505"), (GRIFFIN, "1111"), board(&[("0504", HEAVY, 1)]), &[roll]);
        assert!(hybrid::slides_in(&mut b, 0, "0505", 0));
        assert_eq!((b.units[0].hex.as_deref(), b.board.hexes["0504"].building), (Some(if stands { "0504i" } else { "0504" }), stands));
    }
}

/// TW p.142: the walls keep a part of the infernos out: 6 missiles behind a medium building's walls are 3, and 3 kill one trooper.
#[test]
fn infernos_through_a_wall() {
    let b = duel((GRIFFIN, "0508"), (SUITS, "0504i"), board(&[("0504", MEDIUM, 2)]), &[]);
    assert_eq!(hybrid::walls(&b, 0, 1).map(|(s, inside)| (hybrid::through(6.0, s), inside)), Some((3, false)));
}

#[test]
fn a_kept_reach_minds_the_men_who_have_since_gone_into_a_building() {
    // the bots' guess at where a waiting tank could go is kept (`move_options::possible_ends`); the civilian building its own platoon enters meanwhile
    // closes to it at once
    let mut b = duel((TANK, "0605"), (PLATOON, "0101"), board(&[("0603", CIVILIAN, 1)]), &[]);
    b.units[1].team = b.units[0].team.clone();
    let there = parse_hex_label("0603").unwrap();
    let goes = |b: &Battle| btsim_core::move_options::possible_ends(b, 0).0.iter().any(|s| btsim_core::hex_geometry::ground((s.0, s.1)) == there);
    assert!(goes(&b), "a tank may drive into an empty one");
    b.units[1].hex = Some(btsim_core::hex_geometry::inside_label("0603"));
    assert!(!hybrid::own_men_inside(&b, 0).is_empty(), "the platoon is in it");
    assert!(!goes(&b), "but not onto its own men");
}
