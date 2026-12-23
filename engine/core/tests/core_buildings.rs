//! CORE_BUILDINGS (`buildings.rs`): the Core Rulebook's building rules, pp.130-137, 239, 241. Each test's comment says what the book gives for the
//! case, worked out from the page before the code was run; the test holds the game to it. Dice are taped, so a roll the rule does not call for (or
//! one too few) fails by itself.
//! The boards: a building is a map file's own (type, Construction Factor, height), given its Core class by `buildings::class_of`.
use btsim_core::battle::{Battle, TapeDice};
use btsim_core::board_parser::Board;
use btsim_core::buildings::{self, Class};
use btsim_core::hex_geometry::{hex_label, parse_hex_label};
use btsim_core::los::{mech_height, trace_los_path};
use btsim_core::move_options::{movement_options, PathNotes, StateKey};
use btsim_core::attack_resolution::SideReport;
use btsim_core::physical::{attack_options, base_tn_for, PhysOption, PhysicalBot};
use btsim_core::scenario::{Scenario, SetupPaths};
use serde_json::{json, Value};
use std::path::PathBuf;

/// A building `levels` high of Construction Factor `cf` (type 1-5) on level 0 ground.
fn bldg(kind: i64, cf: i64, levels: i64) -> Value {
    json!({"building": [kind.to_string()], "bldg_cf": [cf.to_string()], "bldg_elev": [levels.to_string()]})
}

const LIGHT: (i64, i64) = (2, 40);
const MEDIUM: (i64, i64) = (3, 55);
const HEAVY: (i64, i64) = (3, 90);
const HARDENED: (i64, i64) = (4, 120);
const CIVILIAN: (i64, i64) = (1, 15);

fn board(special: &[(&str, (i64, i64), i64)]) -> Board {
    let mut hexes = serde_json::Map::new();
    for x in 1..=11 {
        for y in 1..=11 {
            hexes.insert(format!("{:02}{:02}", x, y), json!({"level": 0, "impassable": false, "features": {}}));
        }
    }
    for (l, (kind, cf), levels) in special {
        hexes.insert(l.to_string(), json!({"level": 0, "impassable": false, "features": bldg(*kind, *cf, *levels)}));
    }
    let mut b = Board::from_json(&json!({"width": 11, "height": 11, "hexes": hexes}));
    btsim_core::terrain_rules::prepare_board(&mut b, true, true).unwrap();
    buildings::prepare(&mut b, "strength");
    b
}

const GRIFFIN: &str = "Griffin GRF-1N.mtf"; // 55 tons, medium: walk 5, run 8, jump 5; Piloting 5
const ATLAS: &str = "Atlas AS7-K.mtf"; // 100 tons, assault: walk 3, run 5
const COMMANDO: &str = "Commando COM-2D.mtf"; // 25 tons, light

/// Unit 0 and unit 1, each at (hex, facing), on `brd`; the rolls the test says will be made, in order ('r' = 2D6).
fn duel(a: (&str, &str, &str), d: (&str, &str, &str), brd: Board, rolls: &[i64]) -> Battle {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let settings = json!({"MECH_RED_MTF": a.0, "MECH_BLUE_MTF": d.0, "DEPLOYMENT": "fixed_hexes", "CORE_BUILDINGS": true});
    let mut b = Scenario::from_settings(&settings, &SetupPaths::at(&root)).unwrap().battle(Box::new(TapeDice::new(vec![])));
    b.board = brd;
    b.board_changed();
    for (u, x) in [a, d].iter().enumerate() {
        b.units[u].hex = Some(x.1.to_string());
        b.units[u].facing = x.2.to_string();
    }
    tape(&mut b, rolls);
    b
}

fn tape(b: &mut Battle, rolls: &[i64]) {
    *b.dice.borrow_mut() = Box::new(TapeDice::new(rolls.iter().map(|r| ('r', 0, *r)).collect()));
}
fn used(b: &Battle) -> usize {
    b.dice.borrow().used()
}
fn xy(l: &str) -> (i64, i64) {
    parse_hex_label(l).unwrap()
}
fn options(b: &Battle, u: usize) -> Vec<StateKey> {
    movement_options(b, u, None, None, true, &mut PathNotes::default())
}
/// The cheapest MP each mode needs to end in place `l`, None when it cannot.
fn cost(b: &Battle, u: usize, l: &str, mode: &str) -> Option<i64> {
    let t = xy(l);
    options(b, u).iter().filter(|k| (k.0, k.1) == t && k.4 == mode).map(|k| k.5).min()
}
fn armor(b: &Battle, u: usize) -> f64 {
    b.units[u].locations.values().map(|l| l.armor.f() + l.structure.f() + l.rear_armor.map_or(0.0, |r| r.f())).sum()
}
fn log_has(b: &Battle, words: &str) -> bool {
    b.log.lines.iter().any(|l| l.contains(words))
}

// ---- the map ----------------------------------------------------------------------------------------------------------

#[test]
fn a_map_building_gets_the_class_of_its_strength_or_its_name() {
    let class = |kind: i64, cf: i64, extra: Option<(&str, &str)>, by: &str| {
        let mut f = bldg(kind, cf, 2);
        if let Some((k, v)) = extra {
            f[k] = json!([v]);
        }
        let mut b = Board::from_json(&json!({"width": 1, "height": 1, "hexes": {"0101": {"level": 0, "impassable": false, "features": f}}}));
        btsim_core::terrain_rules::prepare_board(&mut b, true, true).unwrap();
        buildings::prepare(&mut b, by);
        b.hexes["0101"].bld.unwrap()
    };
    use Class::*;
    for (cf, want) in [(1, Civilian), (15, Civilian), (16, Light), (40, Light), (41, Medium), (65, Medium), (66, Heavy), (90, Heavy), (91, Hardened), (150, Hardened)] {
        assert_eq!(class(2, cf, None, "strength").class, want, "CF {cf}");
    }
    for (kind, want) in [(1, Light), (2, Medium), (3, Heavy), (4, Hardened)] {
        assert_eq!(class(kind, 15, None, "name").class, want, "type {kind} by name");
    }
    assert_eq!(class(2, 40, Some(("bldg_class", "2")), "strength").class, Heavy, "a fortress of CF 40 stands like CF 80");
    assert!(class(5, 120, None, "strength").wall && class(3, 60, Some(("bldg_class", "3")), "strength").wall, "walls and gun emplacements");
    assert!(!class(3, 60, None, "strength").wall);
}

#[test]
fn the_buildings_table_p131() {
    let row = |c: Class| (c.threshold(), c.destroy_tn(), c.rank());
    assert_eq!([Class::Light, Class::Medium, Class::Heavy, Class::Hardened, Class::CastleBrian].map(row), [(8, 7, 1), (10, 9, 2), (14, 10, 3), (16, 11, 4), (20, 13, 5)]);
}

#[test]
fn a_board_with_interiors_survives_being_saved() {
    let b = board(&[("0504", HEAVY, 3)]);
    assert_eq!((b.hexes["0504"].level, b.hexes["0504i"].level), (3, 0));
    let back = Board::from_json(&b.to_json());
    assert_eq!(b.to_json(), back.to_json());
    assert!(back.interiors && back.hexes["0504i"].interior);
}

// ---- moving -----------------------------------------------------------------------------------------------------------

/// p.132: +1 MP to enter, at ground level; the roof only by jumping. p.131: a medium 'Mech forces light and medium buildings, not heavy ones.
#[test]
fn walking_goes_inside_and_jumping_goes_on_the_roof() {
    let b = duel((GRIFFIN, "0505", "N"), (ATLAS, "1111", "N"), board(&[("0504", MEDIUM, 2)]), &[]);
    assert_eq!(cost(&b, 0, "0504i", "Walk"), Some(2), "1 MP for the hex, 1 for the building");
    assert_eq!((cost(&b, 0, "0504", "Walk"), cost(&b, 0, "0504", "Run")), (None, None), "no way up from the ground");
    assert!(cost(&b, 0, "0504", "Jump").is_some() && cost(&b, 0, "0504i", "Jump").is_none(), "a jump lands on the roof (p.132)");
    // back out again: no surcharge for leaving, and the facing changes are paid as ever
    let b = duel((GRIFFIN, "0504i", "N"), (ATLAS, "1111", "N"), board(&[("0504", MEDIUM, 2)]), &[]);
    assert_eq!(cost(&b, 0, "0503", "Walk"), Some(1));
}

/// p.131: the Atlas (assault) forces any class; the Griffin a heavy one only by careful entry (p.133: running, the whole move, straight ahead).
#[test]
fn a_building_too_strong_to_force_can_only_be_entered_with_care() {
    let b = duel((GRIFFIN, "0505", "N"), (ATLAS, "0705", "N"), board(&[("0504", HEAVY, 2), ("0704", HARDENED, 2)]), &[]);
    assert_eq!(cost(&b, 0, "0504i", "Walk"), None);
    let ends: Vec<StateKey> = options(&b, 0).into_iter().filter(|k| (k.0, k.1) == xy("0504i")).collect();
    assert_eq!(ends, vec![(xy("0504i").0, xy("0504i").1, 0, 1, "Run", 8)], "one careful entry: the facing kept, one hex, the whole run");
    assert_eq!(cost(&b, 1, "0704i", "Walk"), Some(2), "an assault 'Mech forces a hardened building");
}

/// p.131: nobody walks into a wall; its roof is a roof.
#[test]
fn a_wall_is_solid_at_ground_level() {
    let b = duel((GRIFFIN, "0505", "N"), (ATLAS, "1111", "N"), board(&[("0504", (5, 40), 2)]), &[]);
    assert_eq!((cost(&b, 0, "0504i", "Walk"), cost(&b, 0, "0504i", "Run"), cost(&b, 0, "0504", "Jump").is_some()), (None, None, true));
}

/// p.134: from a roof to an adjacent roof at the same level or one lower, not two lower, not down to the ground, not onto a civilian roof.
#[test]
fn roof_to_roof() {
    let b = duel(
        (GRIFFIN, "0505", "N"),
        (ATLAS, "1111", "N"),
        board(&[("0505", HEAVY, 4), ("0504", HEAVY, 4), ("0605", HEAVY, 3), ("0606", HEAVY, 2), ("0405", CIVILIAN, 4)]),
        &[],
    );
    let walk = |l: &str| cost(&b, 0, l, "Walk");
    assert_eq!(walk("0504"), Some(1), "same level");
    let near = [walk("0605"), walk("0405"), walk("0506"), walk("0504i"), walk("0506i")];
    assert_eq!((near[1], near[2], near[3], near[4]), (None, None, None, None), "civilian roof, ground, inside from a roof");
    let one_down = walk("0605");
    assert!(one_down.is_some_and(|c| c >= 2), "one level lower: {one_down:?}");
}

/// p.132: one 'Mech inside and one on the roof of a building of two levels or more; a Level 1 building holds one, in or on it.
#[test]
fn how_many_fit() {
    for (levels, also) in [(1, vec!["0504", "0504i"]), (2, vec!["0504i"])] {
        let mut b = duel((GRIFFIN, "0505", "N"), (ATLAS, "0504i", "N"), board(&[("0504", HARDENED, levels)]), &[]);
        assert_eq!(btsim_core::forces::occupied_labels(&mut b, 0), also, "{levels} level(s), a 'Mech inside: where nobody else may end");
        b.units[1].hex = Some("0504".into());
        assert_eq!(btsim_core::forces::occupied_labels(&mut b, 0).len(), also.len(), "and the same from the roof");
    }
}

/// p.132: a forced entry is a PSR at +1 (Griffin: 5 + 1 = 6). Made: inside, and the move goes on.
#[test]
fn a_forced_entry_that_works() {
    let mut b = duel((GRIFFIN, "0505", "N"), (ATLAS, "1111", "N"), board(&[("0504", LIGHT, 4)]), &[6]);
    assert_eq!(buildings::stepped(&mut b, 0, "0504i", "N", false), None);
    assert_eq!(used(&b), 1, "the PSR and nothing else");
    assert!(!b.units[0].prone);
}

/// p.132: failed (5): no fall, but a Destroy Check at once (light: 7). A 6 leaves it standing and the 'Mech inside; a 7 brings it down on the 'Mech:
/// 4 levels less the 2 it stands in = 2 levels at half the Threshold of 8 = 8 damage, in groups of 5 and 3 on the front (p.137).
#[test]
fn a_forced_entry_that_fails() {
    let mut b = duel((GRIFFIN, "0505", "N"), (ATLAS, "1111", "N"), board(&[("0504", LIGHT, 4)]), &[5, 6]);
    assert_eq!(buildings::stepped(&mut b, 0, "0504i", "N", false), None, "the building stands: the move goes on");
    assert!(!b.units[0].prone, "a failed forced entry is no fall");
    let mut b = duel((GRIFFIN, "0505", "N"), (ATLAS, "1111", "N"), board(&[("0504", LIGHT, 4)]), &[5, 7, 7, 8]);
    let before = armor(&b, 0);
    assert!(buildings::stepped(&mut b, 0, "0504i", "N", false).is_some());
    assert_eq!(before - armor(&b, 0), 8.0);
    assert_eq!((b.units[0].hex.as_deref(), b.board.hexes["0504"].level), (Some("0504"), 0), "it stands in the rubble at ground level");
    assert!(b.board.hexes["0504"].features.has("rubble") && !b.board.hexes["0504"].building);
}

/// p.133: careful entry rolls nothing. p.241: a superheavy's forced entry always fails and it cannot be careful.
#[test]
fn careful_entry_and_superheavies() {
    let mut b = duel((GRIFFIN, "0505", "N"), (ATLAS, "1111", "N"), board(&[("0504", HEAVY, 2)]), &[]);
    assert_eq!(buildings::stepped(&mut b, 0, "0504i", "N", true), None);
    assert_eq!(used(&b), 0);
    let mut b = duel((ATLAS, "0505", "N"), (GRIFFIN, "1111", "N"), board(&[("0504", HEAVY, 2)]), &[9]);
    b.units[0].mass = Some(150);
    assert_eq!(buildings::careful_entry(&b, 0, xy("0505"), 0, 5), None);
    assert_eq!(cost(&b, 0, "0504i", "Walk"), Some(1), "it does not pay the +1 MP (p.241)");
    assert_eq!(buildings::stepped(&mut b, 0, "0504i", "N", false), None);
    assert_eq!(used(&b), 1, "no PSR, only the Destroy Check: 9 against a heavy building's 10");
}

/// p.132: a civilian building falls to anything that walks in, with no roll and no harm; one under 4 levels leaves no rubble (p.136).
#[test]
fn a_civilian_building_falls_at_a_touch() {
    for (levels, rubble) in [(3, false), (4, true)] {
        let mut b = duel((COMMANDO, "0505", "N"), (ATLAS, "1111", "N"), board(&[("0504", CIVILIAN, levels)]), &[]);
        let before = armor(&b, 0);
        assert_eq!(cost(&b, 0, "0504i", "Walk"), Some(2));
        buildings::stepped(&mut b, 0, "0504i", "N", false);
        assert_eq!((armor(&b, 0), b.board.hexes["0504"].features.has("rubble"), b.board.hexes["0504"].level), (before, rubble, 0), "{levels} levels");
    }
}

/// p.134: 2 on the Destroy Check for each weight class too heavy. The Atlas (assault, 4) on a medium roof (2): +4 against 9, so a 4 holds and a 5
/// does not; it then falls 2 levels. A quad counts one class lighter (p.239).
#[test]
fn a_roof_too_weak_for_the_mech() {
    let mut b = duel((ATLAS, "0504", "N"), (GRIFFIN, "1111", "N"), board(&[("0504", MEDIUM, 2)]), &[4]);
    buildings::arrived(&mut b, 0, "0504", true);
    assert!(!b.units[0].prone && b.board.hexes["0504"].building);
    let mut b = duel((GRIFFIN, "0504", "N"), (ATLAS, "1111", "N"), board(&[("0504", MEDIUM, 2)]), &[]);
    buildings::arrived(&mut b, 0, "0504", true);
    assert_eq!(used(&b), 0, "a medium 'Mech on a medium roof rolls nothing");
    assert_eq!((buildings::limit_of(&b.units[0]).weight, buildings::limit_of(&b.units[1]).weight), (2, 4));
}

// ---- sight and cover ---------------------------------------------------------------------------------------------------

/// p.136: +2 to hit a 'Mech wholly inside; a standing one in a Level 1 building has partial cover (+1) instead, a prone one there is inside.
#[test]
fn shots_at_a_mech_inside() {
    for (levels, prone, want) in [(1, false, 1), (1, true, 2), (2, false, 2), (4, false, 2)] {
        let b = board(&[("0504", HEAVY, levels)]);
        let r = trace_los_path(xy("0508"), xy("0504i"), &b, mech_height(false, false), mech_height(prone, false)).unwrap().result;
        assert_eq!((r.los, r.modifier), (true, want), "{levels} level(s), prone {prone}");
    }
    // from inside looking out nothing is added
    let b = board(&[("0504", HEAVY, 3)]);
    assert_eq!(trace_los_path(xy("0504i"), xy("0508"), &b, mech_height(false, false), mech_height(false, false)).unwrap().result.modifier, 0);
}

/// p.135: inside a building of two levels or more nobody sees its roof, or an adjacent such roof, and the other way round.
#[test]
fn inside_and_roof_do_not_see_each_other() {
    let h = mech_height(false, false);
    let b = board(&[("0504", HEAVY, 2), ("0503", HEAVY, 2), ("0508", HEAVY, 1), ("0507", HEAVY, 1)]);
    let sees = |a: &str, t: &str| trace_los_path(xy(a), xy(t), &b, h, h).unwrap().result.los;
    assert!(!sees("0504i", "0504") && !sees("0504", "0504i"), "the same building");
    assert!(!sees("0504i", "0503") && !sees("0503", "0504i"), "the next one");
    assert!(sees("0504i", "0503i") && sees("0504", "0503"), "inside to inside, roof to roof");
}

/// A building stands in the way like a hill of its height (p.135).
#[test]
fn a_building_blocks_the_line_behind_it() {
    let h = mech_height(false, false);
    let b = board(&[("0505", HEAVY, 2), ("0805", HEAVY, 1)]);
    let sees = |a: &str, t: &str| trace_los_path(xy(a), xy(t), &b, h, h).unwrap().result.los;
    assert!(!sees("0508", "0502"));
    assert!(sees("0808", "0802"), "over one of a single level");
}

// ---- damage -------------------------------------------------------------------------------------------------------------

/// p.135: 21-30 points +1, 31-40 +2; 20 or less nothing.
#[test]
fn the_destroy_check_modifier() {
    assert_eq!([8, 20, 21, 30, 31, 40, 41].map(buildings::damage_modifier), [0, 0, 1, 1, 2, 2, 3]);
}

/// p.135: each attacker's own damage in the phase is measured against the Threshold (light 8). Two attackers at 7 roll nothing; one at 4 + 4 rolls;
/// what does not bring it down is gone by the next phase.
#[test]
fn damage_is_counted_by_attacker_and_by_phase() {
    let mut b = duel((GRIFFIN, "0508", "N"), (ATLAS, "0509", "N"), board(&[("0504", LIGHT, 2)]), &[6, 7]);
    buildings::strike(&mut b, 0, "0504", 7);
    buildings::strike(&mut b, 1, "0504i", 7);
    buildings::end_of_phase(&mut b);
    assert_eq!(used(&b), 0);
    buildings::strike(&mut b, 0, "0504", 4);
    buildings::strike(&mut b, 0, "0504", 4);
    buildings::end_of_phase(&mut b);
    assert_eq!((used(&b), b.board.hexes["0504"].building), (1, true), "8 points: a check, and a 6 does not reach 7");
    buildings::strike(&mut b, 0, "0504", 7);
    buildings::end_of_phase(&mut b);
    assert_eq!(used(&b), 1, "nothing is carried over");
    buildings::strike(&mut b, 0, "0504", 8);
    buildings::end_of_phase(&mut b);
    assert!(!b.board.hexes["0504"].building, "the 7");
}

/// p.137: the one inside takes the levels above it, then the one on the roof falls onto it.
#[test]
fn a_collapse_with_a_mech_inside_and_one_on_the_roof() {
    // heavy, 4 levels: 2 levels above the Atlas at 14 / 2 = 7 a level: 14 damage in groups of 5, 5, 4
    let mut b = duel((ATLAS, "0504i", "N"), (COMMANDO, "0504", "N"), board(&[("0504", HEAVY, 4)]), &[7, 7, 7]);
    let before = armor(&b, 0);
    *b.dice.borrow_mut() = Box::new(btsim_core::dice::PcgDice::new(5));
    buildings::collapse(&mut b, "0504");
    assert!(before - armor(&b, 0) >= 14.0, "{}", before - armor(&b, 0));
    assert!(log_has(&b, "under 2 levels of it: 14 damage"));
    assert!(log_has(&b, "falls 4 levels with the roof"));
    assert_ne!(b.units[0].hex, b.units[1].hex, "two 'Mechs cannot share the rubble");
    assert_eq!(b.board.hexes["0504"].level, 0);
}

/// pp.133, 136, p.181: a blast on the ground in a building's hex reaches the building and whoever is inside, not the roof.
#[test]
fn a_blast_in_the_street_spares_the_roof() {
    let mut b = duel((ATLAS, "0504i", "N"), (ATLAS, "0504", "N"), board(&[("0504", HARDENED, 3)]), &[7, 7, 7, 7, 7, 7, 7, 7]);
    let (inside, roof) = (armor(&b, 0), armor(&b, 1));
    btsim_core::artillery::area_strike(&mut b, 1, xy("0510"), xy("0504"), 20, 10, None);
    assert!(armor(&b, 0) < inside && armor(&b, 1) == roof);
    assert_eq!(b.buildings.hits.iter().map(|h| (h.0, h.2)).collect::<Vec<_>>(), vec![(1, 20)]);
}

/// Kicks whatever it is told to, with the base number it is given.
struct Kicker;
impl PhysicalBot for Kicker {
    fn target_of(&mut self, _: &mut Battle, attacker: usize) -> Option<usize> {
        (attacker == 0).then_some(1)
    }
    fn choose_physical(&mut self, b: &mut Battle, a: usize, t: usize) -> Option<(i64, Vec<PhysOption>, btsim_core::mech_state::ArcAction)> {
        let kick = attack_options(b, a, t, None).get("kick").expect("a kick is there")[0].clone();
        Some((base_tn_for(b, a, t), vec![kick], btsim_core::arcs::current_action(&b.units[a])))
    }
}

/// p.136, p.66: a kick that hits a standing 'Mech in a Level 1 building strikes the building with its 20 points (the Atlas, 100 tons / 5): over a
/// heavy building's Threshold of 14, so a Destroy Check with no modifier (20 is not 21), and the 'Mech has neither damage nor a kick's PSR.
#[test]
fn a_kick_at_legs_behind_a_wall() {
    let mut b = duel((ATLAS, "0505", "N"), (ATLAS, "0504i", "N"), board(&[("0504", HEAVY, 1)]), &[12]);
    assert!(buildings::half_inside(&b, 1));
    let before = armor(&b, 1);
    let mut reports = vec![SideReport::default(), SideReport::default()];
    btsim_core::physical::run_physical_units(&mut b, &[0, 1], &mut reports, &mut Kicker);
    assert_eq!((armor(&b, 1), used(&b)), (before, 1), "{:?}", b.log.lines);
    assert_eq!(b.buildings.hits, vec![(0, "0504".to_string(), 20)]);
    tape(&mut b, &[9]);
    buildings::end_of_phase(&mut b);
    assert!(b.board.hexes["0504"].building && used(&b) == 1);
}

/// p.135: a building beside a 'Mech can be punched and kicked, where the building stands at the height of the limb; never the one it is in, nor from the
/// ground, and a push needs a unit.
#[test]
fn what_reaches_a_building() {
    let kinds = |b: &mut Battle| -> Vec<(String, Vec<&'static str>)> { btsim_core::physical::building_options(b, 0).into_iter().map(|(l, o)| (l, o.keys().copied().collect())).collect() };
    let row = |own: i64, next: i64, at: &str| {
        let mut b = duel((ATLAS, at, "N"), (GRIFFIN, "0101", "N"), board(&[("0505", MEDIUM, own), ("0504", LIGHT, next)]), &[]);
        kinds(&mut b)
    };
    let both = vec![("0504".to_string(), vec!["punch", "kick"])];
    assert_eq!(row(1, 1, "0505i"), both, "from inside one building at the next");
    assert_eq!(row(2, 3, "0505"), both, "from a roof of Level 2 at the top level of the next building");
    assert_eq!(row(2, 2, "0505"), vec![], "from a roof no lower than the next one");
    let mut b = duel((ATLAS, "0506", "S"), (GRIFFIN, "0101", "N"), board(&[("0505", LIGHT, 2)]), &[]);
    assert_eq!(kinds(&mut b), vec![], "behind it");
    b.units[0].facing = "N".into();
    assert_eq!(kinds(&mut b).len(), 1);
    b.units[0].prone = true;
    assert_eq!(kinds(&mut b), vec![]);
}

/// Two punches at the building ahead, with nobody to hit.
struct Puncher;
impl PhysicalBot for Puncher {
    fn target_of(&mut self, _: &mut Battle, _: usize) -> Option<usize> {
        None
    }
    fn choose_physical(&mut self, _: &mut Battle, _: usize, _: usize) -> Option<(i64, Vec<PhysOption>, btsim_core::mech_state::ArcAction)> {
        unreachable!()
    }
    fn strike_building(&mut self, b: &mut Battle, a: usize) -> Vec<PhysOption> {
        btsim_core::physical::building_options(b, a).pop().map(|(_, mut o)| o.shift_remove("punch").unwrap()).unwrap_or_default()
    }
}

/// p.135: blows at a building need no roll, and one unit's damage of the phase is added up against the Threshold: the Atlas's two punches of 10 against a
/// medium building's 9, one Destroy Check (9) with no modifier (20 is not 21). A single punch would have been over it too; a light 'Mech's two of 3 are not.
#[test]
fn two_punches_at_a_building() {
    for (unit, damage, rolls) in [(ATLAS, 10, vec![9]), (COMMANDO, 3, vec![])] {
        let mut b = duel((unit, "0505", "N"), (GRIFFIN, "0101", "N"), board(&[("0504", MEDIUM, 2)]), &[]);
        let mut reports = vec![SideReport::default(), SideReport::default()];
        btsim_core::physical::run_physical_units(&mut b, &[0, 1], &mut reports, &mut Puncher);
        assert_eq!(b.buildings.hits, vec![(0, "0504".to_string(), damage); 2], "{:?}", b.log.lines);
        assert_eq!(used(&b), 0);
        tape(&mut b, &rolls);
        buildings::end_of_phase(&mut b);
        assert_eq!((used(&b), b.board.hexes["0504"].building), (rolls.len(), rolls.is_empty()));
    }
}

// ---- being thrown about ----------------------------------------------------------------------------------------------------

/// p.133: a 'Mech displaced into a building is inside it (no roll to get in) and the building makes a Destroy Check at once.
#[test]
fn pushed_into_a_building() {
    let mut b = duel((ATLAS, "0506", "N"), (GRIFFIN, "0505", "N"), board(&[("0504", MEDIUM, 2)]), &[]);
    let (kind, place, _) = btsim_core::movement_attacks::displacement_of(&mut b, 1, "0505", 0);
    assert_eq!((kind, place.as_deref()), ("moved", Some("0504i")));
    tape(&mut b, &[8]);
    b.units[1].hex = Some("0504i".into());
    buildings::arrived(&mut b, 1, "0504i", false);
    assert_eq!((used(&b), b.board.hexes["0504"].building), (1, true), "8 against a medium building's 9");
}

/// With the option off nothing here exists: no interiors, and the building is the passive block it was.
#[test]
fn off_is_the_passive_building() {
    let mut raw = json!({"width": 3, "height": 3, "hexes": {}});
    for x in 1..=3 {
        for y in 1..=3 {
            raw["hexes"][format!("{:02}{:02}", x, y)] = json!({"level": 0, "impassable": false, "features": if (x, y) == (2, 2) { bldg(2, 40, 2) } else { json!({}) }});
        }
    }
    let mut b = Board::from_json(&raw);
    btsim_core::terrain_rules::prepare_board(&mut b, true, true).unwrap();
    assert!(!b.interiors && b.hexes.len() == 9 && b.hexes["0202"].bld.is_none() && b.hexes["0202"].level == 2);
    assert_eq!(hex_label(1, xy("0202").1).unwrap(), "0202");
}

/// Core p.48: two 'Mechs never end in one hex. One stopped (by a mine, by a building coming down) in a hex another stands in pushes it out.
#[test]
fn stopped_where_another_stands() {
    let mut b = duel((ATLAS, "0506", "N"), (GRIFFIN, "0506", "S"), board(&[]), &[12]);
    btsim_core::domino::stopped_in_occupied(&mut b, 0);
    assert_eq!(b.units[0].hex.as_deref(), Some("0506"), "the one that was stopped stays");
    assert_ne!(b.units[1].hex.as_deref(), Some("0506"), "the one that stood there has made room");
}

// ---- a person's game ---------------------------------------------------------------------------------------------------

/// Takes every way into a building it is offered: with care when there is one, else forced, failing on purpose when it costs an even number of MP.
fn play_into_buildings(game: &btsim_core::play_session::Game) -> Value {
    loop {
        let p = game.poll(std::time::Duration::from_secs(60));
        match p["state"].as_str().unwrap() {
            "done" => return p["end"].clone(),
            "failed" => panic!("the engine stopped: {}", p["error"]),
            "waiting" => continue,
            _ => {}
        }
        let r = &p["request"];
        let ans = match r["kind"].as_str().unwrap() {
            "deploy" => json!({"hex": r["hexes"][0], "facing": "S"}),
            "move_order" | "fire_order" => json!({"unit": r["candidates"][0]}),
            "movement" => {
                let rows = r["options"].as_array().unwrap();
                let inside = |o: &&Value| o["hex"].as_str().unwrap().ends_with('i');
                if let Some(o) = rows.iter().find(|o| o["careful"] == true) {
                    json!({"hex": o["hex"], "facing": o["facing"], "mode": o["mode"], "careful": true})
                } else if let Some(o) = rows.iter().filter(inside).max_by_key(|o| o["mp"].as_i64()) {
                    // (nothing counted here: a resumed player starts afresh)
                    json!({"hex": o["hex"], "facing": o["facing"], "mode": o["mode"], "smash": o["mp"].as_i64().unwrap() % 2 == 0})
                } else {
                    rows.iter().max_by_key(|o| o["mp"].as_i64()).map_or(json!({"stay": true}), |o| json!({"hex": o["hex"], "facing": o["facing"], "mode": o["mode"]}))
                }
            }
            "target" => json!({"target": if r["secondary"] == true { Value::Null } else { r["enemies"][0]["id"].clone() }}),
            "declaration" => json!({"weapons": r["weapons"].as_array().unwrap().iter().filter(|w| w["in_range"] == true && w["needs_twist"] == false).map(|w| w["id"].clone()).collect::<Vec<_>>()}),
            "physical" => json!({"kind": r["kinds"][0]["kind"]}),
            "stand_up" => json!({"stand": true}),
            "boost" | "jump_boost" => json!({"use": false}),
            "spot" | "tag" => json!({"target": null}),
            _ => json!({}),
        };
        game.answer(p["seq"].as_u64().unwrap(), ans).unwrap();
    }
}

/// A game in a city, saved part-way and carried on, ends as it would have: the ways in the player chose are in the save, and so is what fell.
#[test]
fn a_saved_game_among_buildings_goes_on_the_same() {
    use btsim_core::play_session::Game;
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("core_buildings_test_{}", std::process::id()));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "ev_core_buildings_a/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    let sc = std::sync::Arc::new(Scenario::load(&dir.join("ev_core_buildings_a")));
    let team = sc.battle(Box::new(btsim_core::dice::PcgDice::new(1))).units[0].team.clone().unwrap();
    let all_ways = |w: &Value| ["\"careful\":true", "\"smash\":true", "\"smash\":false"].iter().all(|k| w["orders"].to_string().contains(k));
    let (seed, whole) = (1..=12).map(|s| (s, play_into_buildings(&Game::start(sc.clone(), s, vec![team.clone()], json!({}), None)))).find(|(_, w)| all_ways(w)).expect("a game in which the player uses every way in");
    let events = whole["orders"]["events"].as_array().unwrap().clone();
    for cut in [events.len() / 3, 2 * events.len() / 3] {
        let mut saved = whole["orders"].clone();
        saved["events"] = json!(events[..cut]);
        let end = play_into_buildings(&Game::start(sc.clone(), seed, vec![team.clone()], json!({}), Some(saved)));
        for k in ["winner", "turns", "destroyed", "units", "decisions", "replay"] {
            assert_eq!(whole[k], end[k], "cut at event {} of {}: '{}' differs", cut, events.len(), k);
        }
    }
}

// ---- everybody else (the owner, 2026-12-22: "works with mechs only, with other units not being able to enter buildings") -------------------------

/// Unit `u` becomes the unit of this .blk file, where the one before it stood.
fn becomes(b: &mut Battle, u: usize, blk: &str) {
    let (db, mut out) = (btsim_core::equipment::EquipmentDb::shared(), String::new());
    let mut m = btsim_core::unit_kind::parse_unit(db, blk, &mut out).unwrap();
    let old = &b.units[u];
    (m.hex, m.facing, m.side_name, m.team) = (old.hex.clone(), old.facing.clone(), old.side_name.clone(), old.team.clone());
    b.units[u] = m;
}
const TANK: &str = include_str!("vehicles/vedette.blk");
const PROTO: &str = include_str!("vehicles/centaur.blk");

/// The Vedette with a rotor in place of its turret.
fn vtol() -> String {
    let t = TANK.replace('\r', "");
    let gun = t.split("<Turret Equipment>").nth(1).unwrap().split("</Turret Equipment>").next().unwrap().to_string();
    t.replace("Tracked", "VTOL").replace("20\n18\n18\n20\n20", "15\n10\n10\n8\n2").replace("50.0", "25.0").replace(&format!("<Turret Equipment>{gun}</Turret Equipment>"), "<Rotor Equipment>\n</Rotor Equipment>")
}

#[test]
fn a_tank_and_a_protomech_go_round_buildings_of_every_class() {
    for class in [CIVILIAN, LIGHT, HEAVY] {
        for unit in [TANK, PROTO] {
            let mut b = duel((GRIFFIN, "0505", "N"), (GRIFFIN, "1111", "N"), board(&[("0504", class, 1)]), &[]);
            becomes(&mut b, 0, unit);
            let on_foot: Vec<_> = options(&b, 0).into_iter().filter(|k| k.4 != "Jump").map(|k| (k.0, k.1)).collect();
            assert!(!on_foot.contains(&xy("0504i")) && !on_foot.contains(&xy("0504")), "{class:?}");
            assert!(on_foot.contains(&xy("0503")), "past it, to the hex behind");
        }
    }
}

/// Men with jump packs: 3 hexes in the air, 1 on foot.
fn jumpers() -> String {
    let t = include_str!("vehicles/field_guns_uac10.blk").replace('\r', "").replace("Motorized", "Jump");
    let guns = t.split("<Field Guns Equipment>").nth(1).unwrap().split("</Field Guns Equipment>").next().unwrap().to_string();
    t.replace(&format!("<Field Guns Equipment>{guns}</Field Guns Equipment>"), "")
}

#[test]
fn men_jump_on_roofs_that_hold_and_never_inside() {
    let brd = |tall: (i64, i64)| board(&[("0506", LIGHT, 1), ("0405", CIVILIAN, 1), ("0504", tall, 9)]);
    let mut b = duel((GRIFFIN, "0505", "N"), (GRIFFIN, "1111", "N"), brd(CIVILIAN), &[]);
    assert!(cost(&b, 0, "0503", "Jump").is_some(), "a 'Mech crashes through the tall civilian building to land behind it (p.132)");
    becomes(&mut b, 0, &jumpers());
    assert!(cost(&b, 0, "0506", "Jump").is_some(), "the light roof");
    assert_eq!(cost(&b, 0, "0405", "Jump"), None, "a civilian roof holds nobody (p.132)");
    assert_eq!(cost(&b, 0, "0503", "Jump"), None, "men do not go through a wall nine levels high");
    assert!(options(&b, 0).iter().all(|k| !btsim_core::hex_geometry::is_inside((k.0, k.1))));
}

#[test]
fn a_tank_pushed_at_a_building_stays_in_front_of_it() {
    // the Griffin in the same place is pushed inside (`pushed_into_a_building`)
    let mut b = duel((GRIFFIN, "0507", "N"), (GRIFFIN, "0506", "N"), board(&[("0505", MEDIUM, 2)]), &[]);
    assert_eq!(btsim_core::movement_attacks::displacement(&b, 1, "0506", 0), ("moved", Some("0505i".to_string()), 0));
    becomes(&mut b, 1, TANK);
    assert_eq!(btsim_core::movement_attacks::displacement(&b, 1, "0506", 0).0, "blocked");
}

#[test]
fn a_vtol_flies_over_a_building_and_does_not_feel_it_fall() {
    let mut b = duel((GRIFFIN, "0506", "N"), (ATLAS, "0504i", "N"), board(&[("0504", LIGHT, 1), ("0503", CIVILIAN, 2)]), &[]);
    becomes(&mut b, 0, &vtol());
    btsim_core::flight::ready(&b.board, &mut b.units);
    let up = b.units[0].airborne().expect("in the air");
    assert!(up >= 3, "over the civilian roof and the Atlas");
    assert!(cost(&b, 0, "0504", "Walk").is_some() && cost(&b, 0, "0503", "Walk").is_some(), "over both, with a 'Mech inside the light one");
    b.units[0].hex = Some("0503".into());
    assert_eq!(buildings::stepped(&mut b, 0, "0503", "N", false), None);
    buildings::collapse(&mut b, "0503");
    assert_eq!((b.units[0].airborne(), used(&b)), (Some(up), 0));
    assert!(!log_has(&b, "falls"));
}
