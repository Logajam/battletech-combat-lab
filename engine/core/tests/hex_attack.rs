//! A hex as a target of the Ranged Attack Phase (`hex_attack.rs`, P20, the owner 2026-12-03): the line of sight to a hex (Core p.58), the
//! to-hit number (p.64: an immobile target, -4; p.66: the hex's own terrain adds nothing), a shot that does nothing to the ground, and
//! fires set by heat or inferno missiles (p.123).
//! Input: the 2 v 2 mirror from engine/reference/scenarios.zip (its units and grassland board).
use btsim_core::battle::Battle;
use btsim_core::dice::PcgDice;
use btsim_core::hex_attack::{self, HexChoice};
use btsim_core::hex_geometry::parse_hex_label;
use btsim_core::scenario::Scenario;
use btsim_core::{attack_resolution, damage_resolution, los};
use std::path::PathBuf;

fn battle(test: &str) -> Battle {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("hex_attack_test_{}_{}", std::process::id(), test));
    let ok = std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "hy_2v2_grass/*", "-d", dir.to_str().unwrap()]).status().unwrap().success();
    assert!(ok, "unzip of the reference scenarios failed");
    let sc = Scenario::load(&dir.join("hy_2v2_grass"));
    let mut b = sc.battle(Box::new(PcgDice::new(7)));
    // a flat field: every hex level 0, no terrain, so the test sets exactly what it needs
    for h in b.board.hexes.values_mut() {
        h.level = 0;
        h.features.0.clear();
    }
    b.board_changed();
    b
}

/// Unit 0 on hex `at` facing north, every other unit far away in a corner.
fn place(b: &mut Battle, at: &str) {
    b.units[0].hex = Some(at.to_string());
    b.units[0].facing = "N".into();
    b.units[0].move_mode = "Stand Still".into();
    let corner = b.board.hexes.keys().max().cloned();
    for u in 1..b.units.len() {
        b.units[u].hex = corner.clone();
    }
}

fn xy(l: &str) -> (i64, i64) {
    parse_hex_label(l).unwrap()
}

#[test]
fn a_hex_next_to_the_target_blocks_only_when_higher() {
    let mut b = battle("los");
    // a column of hexes: 0512 shoots at 0507; 0508 is next to the target on the line
    let (a, t) = (xy("0512"), xy("0507"));
    // the hex just short of the target, on the line: level with the target hex it does not block a shot AT THE HEX (p.58)
    let near = "0508";
    assert!(los::trace_los_to_hex(a, t, &b.board, attack_resolution::standing()).unwrap().result.los);
    b.board.hexes.get_mut(near).unwrap().level = 1;
    b.board_changed();
    // one level higher than the target hex: it hides the ground behind it
    assert!(!los::trace_los_to_hex(a, t, &b.board, attack_resolution::standing()).unwrap().result.los, "a higher hex next to the target hex intervenes");
    // a 'Mech standing in the target hex is still seen over it (the ordinary rule)
    assert!(los::trace_los_path(a, t, &b.board, attack_resolution::standing(), attack_resolution::standing()).unwrap().result.los);
}

#[test]
fn the_target_hex_terrain_adds_nothing_and_a_hex_is_immobile() {
    let mut b = battle("tn");
    place(&mut b, "0512");
    let target = "0509".to_string();
    let flat = hex_attack::prepare(&mut b, 0, &target, true).expect("a clear hex in the open can be targeted");
    b.board.hexes.get_mut(&target).unwrap().features.0.insert("woods".into(), vec!["2".into()]);
    b.board_changed();
    let wooded = hex_attack::prepare(&mut b, 0, &target, true).unwrap();
    assert_eq!(flat.pre_tn, wooded.pre_tn, "heavy woods IN the target hex add nothing to an attack on the hex (p.66)");
    assert_eq!(wooded.los_modifier, 0);
    // a non-artillery weapon in range takes the -4 for an immobile target (p.64)
    let w = damage_resolution::get_weapons(&b.units[0])
        .into_iter()
        .find(|&w| {
            let r = hex_attack::chosen_round(&mut b, 0, w);
            r.is_some_and(|r| !btsim_core::weapon_profiles::is_arrow(&mut b, 0, w) && hex_attack::weapon_tn(&mut b, &wooded, w, &r).is_ok() && !r.plan.thunder_missile())
        })
        .expect("some weapon reaches 3 hexes");
    let r = hex_attack::chosen_round(&mut b, 0, w).unwrap();
    let tn = hex_attack::weapon_tn(&mut b, &wooded, w, &r).unwrap();
    let rm = btsim_core::fire_modes::range_mod(&mut b, 0, w, &r.plan, 3).unwrap();
    assert!(tn <= wooded.pre_tn + rm + r.plan.tn() + 2 + attack_resolution::IMMOBILE_TMM, "tn {} carries the -4 (base {}, range {})", tn, wooded.pre_tn, rm);
    // the own hex is no target
    assert!(hex_attack::prepare(&mut b, 0, "0512", true).is_err());
}

#[test]
fn a_shot_at_the_ground_spends_heat_and_does_nothing() {
    let mut b = battle("ground");
    place(&mut b, "0512");
    let target = "0510".to_string();
    let ctx = hex_attack::prepare(&mut b, 0, &target, false).unwrap();
    let ws: Vec<usize> = damage_resolution::get_weapons(&b.units[0])
        .into_iter()
        .filter(|&w| {
            let r = hex_attack::chosen_round(&mut b, 0, w);
            r.is_some_and(|r| hex_attack::weapon_tn(&mut b, &ctx, w, &r).is_ok() && hex_attack::effect_word(&mut b, 0, w, &r) == "none")
        })
        .collect();
    assert!(!ws.is_empty(), "the unit has a weapon that only hits the ground");
    let mut rep = attack_resolution::SideReport::default();
    let before = b.log.lines.len();
    let fired = hex_attack::fire(&mut b, &ctx, &HexChoice { weapons: ws.clone(), twist: None }, &mut rep);
    assert_eq!(fired.len(), ws.len());
    assert!(rep.weapon_heat >= 0);
    let text = b.log.lines[before..].join("\n");
    assert!(text.contains(&format!("-> hex {}", target)), "the declaration is logged: {}", text);
    assert!(!text.to_lowercase().contains("damage to"), "no damage is printed for the ground: {}", text);
    if text.contains("HIT") {
        assert!(text.contains("the ground does not care"), "{}", text);
    }
    // the hex is now this unit's primary target: its weapons are spent for the phase
    let s = btsim_core::split_fire::state_of(&b, 0).unwrap();
    assert_eq!(s.primary, btsim_core::split_fire::Aim::Hex(target.clone()));
    assert_eq!(s.used, fired);
}

#[test]
fn four_heat_or_four_inferno_missiles_set_woods_alight() {
    let mut b = battle("fire");
    let woods = "0606".to_string();
    b.board.hexes.get_mut(&woods).unwrap().features.0.insert("woods".into(), vec!["1".into()]);
    let swamp_woods = "0706".to_string();
    b.board.hexes.get_mut(&swamp_woods).unwrap().features.0.insert("woods".into(), vec!["1".into()]);
    b.board.hexes.get_mut(&swamp_woods).unwrap().features.0.insert("swamp".into(), vec!["1".into()]);
    let clear = "0806".to_string();
    let building = "0906".to_string();
    b.board.hexes.get_mut(&building).unwrap().features.0.insert("building".into(), vec!["2".into()]);
    b.board.hexes.get_mut(&building).unwrap().features.0.insert("bldg_elev".into(), vec!["2".into()]);
    b.board_changed();
    assert_eq!(hex_attack::ignition_need(&b, &woods), Ok(4));
    assert!(hex_attack::ignition_need(&b, &swamp_woods).is_err(), "swamp keeps woods from burning");
    assert!(hex_attack::ignition_need(&b, &clear).is_err(), "clear ground does not burn");
    assert_eq!(hex_attack::ignition_need(&b, &building), Ok(4), "a Medium building of 2 levels needs 2 x 2 heat (p.136)");
    // 3 heat: not enough; 3 + 1 from a second attacker in the same phase: alight at the end of the phase
    b.hex_ignition = vec![(woods.clone(), 3, 0)];
    hex_attack::ignite(&mut b);
    assert!(!b.fires.contains(&woods));
    b.hex_ignition = vec![(woods.clone(), 4, 0), (clear.clone(), 9, 0), (swamp_woods.clone(), 0, 4), (building.clone(), 0, 4)];
    hex_attack::ignite(&mut b);
    assert!(b.fires.contains(&woods));
    assert!(!b.fires.contains(&clear) && !b.fires.contains(&swamp_woods));
    assert!(b.fires.contains(&building), "4 inferno missiles light a building too");
    assert!(b.hex_ignition.is_empty());
}

#[test]
fn a_spotted_hex_can_be_fired_at_indirectly() {
    let mut b = battle("spot");
    // the attacker: a unit with a weapon that can fire indirectly; the spotter: a teammate
    let Some(a) = (0..b.units.len()).find(|&u| !btsim_core::spotting::indirect_capable(&mut b, u).is_empty()) else {
        eprintln!("hex_attack: no unit with an indirect-fire weapon in the 2 v 2 mirror - indirect test skipped");
        return;
    };
    let s = (0..b.units.len()).find(|&u| u != a && b.units[u].team == b.units[a].team).expect("a teammate");
    let corner = b.board.hexes.keys().max().cloned();
    for u in 0..b.units.len() {
        b.units[u].hex = corner.clone();
        b.units[u].move_mode = "Stand Still".into();
        b.units[u].facing = "N".into();
    }
    b.units[a].hex = Some("0516".into());
    b.units[s].hex = Some("0405".into());
    let target = "0510".to_string();
    // a wall between the attacker and the target hex
    for w in ["0512", "0513"] {
        b.board.hexes.get_mut(w).unwrap().level = 6;
    }
    b.board_changed();
    assert!(!los::trace_los_to_hex(xy("0516"), xy(&target), &b.board, attack_resolution::standing()).unwrap().result.los, "the wall hides the hex");
    assert!(btsim_core::spotting::hex_sight(&b, s, &target).unwrap().0, "the spotter sees it");
    // no spotter: no shot (unless the attacker carries a mortar)
    let alone = hex_attack::prepare(&mut b, a, &target, true);
    assert!(alone.is_err() || alone.as_ref().unwrap().spotter.is_none());
    b.hex_spots = vec![btsim_core::spotting::HexSpot { spotter: s, hex: target.clone(), fires: true, tag: false }];
    let ctx = hex_attack::prepare(&mut b, a, &target, true).expect("a spotted hex can be attacked indirectly");
    assert!(ctx.indirect && ctx.spotter == Some(s));
    // +1 indirect, +1 the spotter also fires (p.70); and the spotter's own attacks take +1
    assert!(ctx.cond_note.contains("indirect"), "{}", ctx.cond_note);
    assert_eq!(btsim_core::spotting::own_attack_modifier(&b, s), 1);
    // a good spotter (+2 in all): a 'Mech mortar uses it (firing alone would be +3)
    assert_eq!(ctx.mortar_alone, 0);
    // a jumping spotter (+3 more): a 'Mech mortar ignores it and fires alone at +3 (TO:AUE p.136; the owner, 2026-12-03)
    b.units[s].move_mode = "Jump".into();
    let worse = hex_attack::prepare(&mut b, a, &target, true).expect("still spotted");
    assert!(worse.mortar_alone < 0, "a mortar should fire alone: {}", worse.mortar_alone);
    b.units[s].move_mode = "Stand Still".into();
    // only weapons that can fire indirectly
    let ok = btsim_core::spotting::indirect_capable(&mut b, a);
    for w in damage_resolution::get_weapons(&b.units[a]) {
        if !ok.contains(&w) {
            assert!(ctx.unavailable.contains(&w));
        }
    }
}

#[test]
fn the_spotting_action_needs_a_friend_who_can_use_it() {
    // Daniel, 2026-12-03: spotting is an action, offered only when a friend could fire indirectly through it (spotting.rs)
    use btsim_core::split_fire::Aim;
    let mut b = battle("spot_action");
    // KEEPER K8: never skips itself (INTEGRATION__KEEPERS.md)
    let a = (0..b.units.len()).find(|&u| !btsim_core::spotting::indirect_capable(&mut b, u).is_empty()).expect("no unit with an indirect-fire weapon in the 2 v 2 mirror: the scenario changed");
    let s = (0..b.units.len()).find(|&u| u != a && b.units[u].team == b.units[a].team).expect("a teammate");
    let corner = b.board.hexes.keys().max().cloned();
    for u in 0..b.units.len() {
        b.units[u].hex = corner.clone();
        b.units[u].move_mode = "Stand Still".into();
        b.units[u].facing = "N".into();
    }
    b.units[a].hex = Some("0516".into());
    b.units[s].hex = Some("0405".into());
    let target = Aim::Hex("0510".to_string());
    for w in ["0512", "0513"] {
        b.board.hexes.get_mut(w).unwrap().level = 6;
    }
    b.board_changed();
    // the attacker sees nothing past its wall, so it cannot spot; the teammate can, for the attacker
    assert!(btsim_core::spotting::set_person_spot(&mut b, a, Some(target.clone()), true).is_err());
    assert_eq!(btsim_core::spotting::spot_users(&mut b, s, &target), vec![a]);
    btsim_core::spotting::set_person_spot(&mut b, s, Some(target.clone()), true).expect("the teammate spots the hex");
    assert_eq!(btsim_core::spotting::own_attack_modifier(&b, s), 1, "a spotter that also fires takes +1 (p.70)");
    let team = b.units[s].team.clone().unwrap();
    let spots = btsim_core::spotting::spots_json(&mut b, &team);
    assert_eq!(spots[0]["adds"].as_i64(), Some(2), "indirect +1, standing still +0, spotter fires +1: {}", spots);
    // hold fire: the +1 goes from both
    btsim_core::spotting::set_person_spot(&mut b, s, Some(target.clone()), false).unwrap();
    assert_eq!(btsim_core::spotting::own_attack_modifier(&b, s), 0);
    assert!(btsim_core::spotting::holds_fire_to_spot(&b, s));
    // once the only friend who could use it has had its turn, there is nobody to spot for
    b.ranged_acted.push(a);
    assert!(btsim_core::spotting::set_person_spot(&mut b, s, Some(target.clone()), true).is_err());
    // stop spotting
    btsim_core::spotting::set_person_spot(&mut b, s, None, true).unwrap();
    assert!(b.hex_spots.is_empty());
}

#[test]
fn a_hex_holding_a_unit_a_friend_spotted_is_spotted_too() {
    // The owner, 2026-12-06: the hex was designated by TAG, an enemy 'Mech stood in it, and an Arrow IV was refused ("no friendly unit spots it"):
    // a TAG hit spots the UNIT (p.70), and the hex it stands in is spotted with it
    let mut b = battle("tagspot");
    let a = 0;
    let s = (0..b.units.len()).find(|&u| u != a && b.units[u].team == b.units[a].team).expect("a teammate");
    let e = (0..b.units.len()).find(|&u| b.units[u].team != b.units[a].team).expect("an enemy");
    let corner = b.board.hexes.keys().max().cloned();
    for u in 0..b.units.len() {
        b.units[u].hex = corner.clone();
        b.units[u].move_mode = "Stand Still".into();
        b.units[u].facing = "N".into();
    }
    b.units[a].hex = Some("0516".into());
    b.units[s].hex = Some("0405".into());
    b.units[e].hex = Some("0404".into());
    b.board_changed();
    assert!(btsim_core::spotting::best_hex_spotter(&mut b, a, "0404").is_none(), "nobody has spotted it yet");
    b.spots.push(btsim_core::spotting::Spot { spotter: s, target: e, fires: true, tag: true });
    let sp = btsim_core::spotting::best_hex_spotter(&mut b, a, "0404").expect("the TAG spot spots the hex the unit stands in");
    assert_eq!(sp.spotter, s);
    assert!(!sp.note.contains("also attacks"), "a TAG spot carries no spotter-attacking modifier: {}", sp.note);
    // another hex is not spotted by it
    assert!(btsim_core::spotting::best_hex_spotter(&mut b, a, "0410").is_none());
}

/// The owner, 2026-12-10 (GATOR): a shot at a hex shows its number as separate items that add up to it, none of them nothing, gunnery first,
/// the hex an immobile target (-4), and no leftover line.
#[test]
fn a_hex_shot_is_shown_as_its_separate_items() {
    let mut b = battle("parts");
    place(&mut b, "0510");
    b.units[0].move_mode = "Walk".into();
    b.units[0].heat_fire_modifier = 1;
    let ctx = hex_attack::prepare(&mut b, 0, "0505", false).expect("the hex can be shot at");
    let rows = hex_attack::weapon_rows(&mut b, &ctx);
    let mut seen = 0;
    for r in &rows {
        let (Some(tn), Some(parts)) = (r["tn"].as_i64(), r["parts"].as_array()) else { continue };
        seen += 1;
        let sum: i64 = parts.iter().map(|p| p[1].as_i64().unwrap()).sum();
        assert_eq!(sum, tn.max(0), "{}: {:?}", r["name"], parts);
        assert!(parts.iter().skip(1).all(|p| p[1].as_i64() != Some(0)), "a part that is nothing: {:?}", parts);
        assert!(!parts.iter().any(|p| p[0] == "other"), "a leftover line: {:?}", parts);
        let label = |l: &str| parts.iter().any(|p| p[0] == l);
        assert!(label("gunnery skill") && label("you walked") && label("your heat") && label("a hex is an immobile target"), "{:?}", parts);
        assert!(!parts.iter().any(|p| p[0].as_str().unwrap().contains("stealth")), "no stealth title with no stealth: {:?}", parts);
    }
    assert!(seen > 0, "at least one weapon has a number");
}
