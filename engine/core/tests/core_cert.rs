//! CERTIFICATION RUNS for the Core Rulebook certification (rules_cert/README.md): small checks, one rule each, run by hand with
//! `cargo test --profile checks -p btsim_core --test core_cert`. NOT part of `run_checks.py` (they are the audit's evidence, not a guard on
//! every change). A test whose name starts with `gap_` shows a rule the game does not follow yet: it passes while the gap is there, and its
//! failure means the gap was closed (then turn it round and re-certify the rule).
use btsim_core::battle::{Battle, TapeDice};
use btsim_core::board_parser::Board;
use btsim_core::combat::build_jump_states;
use btsim_core::dice::PcgDice;
use btsim_core::hex_geometry::parse_hex_label;
use btsim_core::move_options::{movement_options, PathNotes};
use btsim_core::scenario::{Scenario, SetupPaths};
use serde_json::{json, Value};
use std::path::PathBuf;

/// A w x h board of clear level 0 ground, with the given hexes changed: (label, level, features).
fn board(w: i64, h: i64, special: &[(&str, i64, Value)]) -> Board {
    let mut hexes = serde_json::Map::new();
    for x in 1..=w {
        for y in 1..=h {
            hexes.insert(format!("{:02}{:02}", x, y), json!({"level": 0, "impassable": false, "features": {}}));
        }
    }
    for (l, level, f) in special {
        hexes.insert(l.to_string(), json!({"level": level, "impassable": false, "features": f}));
    }
    let mut b = Board::from_json(&json!({"width": w, "height": h, "hexes": hexes}));
    btsim_core::terrain_rules::prepare_board(&mut b, true, true).unwrap();
    b
}

/// Two units standing on `brd`: (unit file in data/, hex, facing) each. Dice: seeded.
fn duel(a: (&str, &str, &str), d: (&str, &str, &str), brd: Board) -> Battle {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..");
    let settings = json!({"MECH_RED_MTF": a.0, "MECH_BLUE_MTF": d.0, "DEPLOYMENT": "fixed_hexes", "VERBOSE": true});
    let mut b = Scenario::from_settings(&settings, &SetupPaths::at(&root)).unwrap().battle(Box::new(PcgDice::new(7)));
    b.board = brd;
    b.board_changed();
    for (u, x) in [a, d].iter().enumerate() {
        b.units[u].hex = Some(x.1.to_string());
        b.units[u].facing = x.2.to_string();
    }
    b
}

#[allow(dead_code)]
fn tape(b: &mut Battle, calls: Vec<(char, i64, i64)>) {
    *b.dice.borrow_mut() = Box::new(TapeDice::new(calls));
}

fn xy(l: &str) -> (i64, i64) {
    parse_hex_label(l).unwrap()
}

/// CR-MOVE-SHORTEST-PATH (p.51): any of several equally short paths may be jumped. A tall hill on the straight line, open ground beside it.
#[test]
fn gap_jump_uses_only_the_straight_line() {
    // 0505 to 0703: two columns over, so several shortest paths; block every hex of the straight line, one at a time
    let (sx, sy) = xy("0505");
    let clear = build_jump_states(&board(9, 9, &[]), sx, sy, 3).unwrap();
    let mut refused = Vec::new();
    for (tx, ty, _) in clear.keys() {
        let target = btsim_core::hex_geometry::hex_label(*tx, *ty).unwrap();
        let dist = btsim_core::los::hex_distance((sx, sy), (*tx, *ty));
        for (hx, hy, _) in clear.keys() {
            if (hx, hy) == (tx, ty) {
                continue;
            }
            let hill = btsim_core::hex_geometry::hex_label(*hx, *hy).unwrap();
            let b = board(9, 9, &[(&hill, 9, json!({}))]);
            // is there still a path of `dist` hexes that never enters the hill?
            let open = {
                let mut layer = vec![(sx, sy)];
                for _ in 0..dist {
                    let mut next = Vec::new();
                    for h in &layer {
                        for d in btsim_core::hex_geometry::FACING_DELTAS {
                            let n = (h.0 + d.0, h.1 + d.1);
                            if n != (*hx, *hy) && btsim_core::hex_geometry::hex_label(n.0, n.1).is_ok_and(|l| b.hexes.contains_key(&l)) && !next.contains(&n) {
                                next.push(n);
                            }
                        }
                    }
                    layer = next;
                }
                layer.contains(&(*tx, *ty))
            };
            let allowed = build_jump_states(&b, sx, sy, 3).unwrap().contains_key(&(*tx, *ty, 0));
            assert!(open || !allowed, "never allows an illegal jump: {} over {}", target, hill);
            if open && !allowed && !refused.contains(&(target.clone(), hill.clone())) {
                refused.push((target.clone(), hill));
            }
        }
    }
    println!("legal jumps refused with one tall hex on the board: {:?}", refused);
    assert!(!refused.is_empty());
}

/// CR-MOVE-STANDING-UP / CR-MOVE-MOVING-WHILE-PRONE (p.51): the MP left after a stand are spent in the declared mode, walk or run.
#[test]
fn a_stand_keeps_the_declared_mode() {
    let mut b = duel(("Griffin GRF-1N.mtf", "0505", "N"), ("Atlas AS7-K.mtf", "0909", "N"), board(9, 9, &[]));
    let walk = btsim_core::mech_state::compute_walk_mp(&b.units[0]);
    let run = btsim_core::mech_state::compute_running_mp(&b.units[0]);
    assert!(walk >= 4);
    let modes = |b: &Battle, left: i64| -> Vec<&'static str> {
        let s: std::collections::BTreeSet<&str> = movement_options(b, 0, Some(left), None, true, &mut PathNotes::default()).into_iter().map(|k| k.4).collect();
        s.into_iter().collect()
    };
    b.stand_walk = Some((0, walk - 2));
    assert_eq!(modes(&b, walk - 2), vec!["Walk"], "declared a walk: the 2 MP come off the walking MP and the rest is walked");
    b.stand_walk = Some((0, -1));
    assert_eq!(modes(&b, run - 2), vec!["Run"], "declared a run: all of it is a run");
}

fn wide(l: &str, level: i64, f: Value) -> (&str, i64, Value) {
    (l, level, f)
}

fn physical_kinds(b: &mut Battle, a: usize, t: usize) -> Vec<String> {
    let o = btsim_core::physical::attack_options(b, a, t, None);
    o.iter().flat_map(|(k, v)| v.iter().map(move |x| format!("{}:{}", k, x.name))).collect()
}

/// CR-CMB2-PUSH (p.83): any standing 'Mech directly in front at the same level may be pushed, whatever lies behind it.
#[test]
fn an_ordinary_push_is_offered() {
    use btsim_core::physical::{attack_options, base_tn_for};
    let two = |special: &[(&str, i64, Value)]| {
        let mut b = duel(("Griffin GRF-1N.mtf", "0505", "N"), ("Atlas AS7-K.mtf", "0504", "N"), board(9, 9, special));
        (attack_options(&mut b, 0, 1, None).get("push").map(|v| (base_tn_for(&b, 0, 1) + v[0].mod_, v[0].damage.f())), b)
    };
    let (flat, b) = two(&[]);
    assert_eq!(flat, Some((b.units[0].piloting - 1, 0.0)), "flat ground: Piloting Skill -1, no damage of its own");
    for (level, drop) in [(-1, false), (2, false), (3, false), (-2, true)] {
        let (p, _) = two(&[wide("0503", level, json!({}))]);
        assert_eq!(p.expect("offered whatever lies behind the target").1 > 0.0, drop, "the hex behind at level {}", level);
    }
    // what forbids it: a prone target, another level, a target not directly in front, an arm's weapon fired, a target already pushed
    let refused = |f: &dyn Fn(&mut Battle)| {
        let mut b = duel(("Griffin GRF-1N.mtf", "0505", "N"), ("Atlas AS7-K.mtf", "0504", "N"), board(9, 9, &[wide("0605", 1, json!({}))]));
        f(&mut b);
        !attack_options(&mut b, 0, 1, None).contains_key("push")
    };
    assert!(refused(&|b| b.units[1].prone = true));
    assert!(refused(&|b| b.units[1].hex = Some("0605".into())));
    assert!(refused(&|b| b.units[0].facing = "NE".into()));
    assert!(refused(&|b| {
        let ppc = btsim_core::damage_resolution::get_weapons(&b.units[0]).into_iter().find(|w| b.units[0].items[*w].name.contains("PPC")).unwrap();
        b.units[0].weapons_fired_this_turn = Some([ppc].into_iter().collect());
    }));
    assert!(refused(&|b| { b.pushed_this_phase.push(1); }));
    // and a computer player still makes only the pushes worth making
    let mut b = duel(("Griffin GRF-1N.mtf", "0505", "N"), ("Atlas AS7-K.mtf", "0504", "N"), board(9, 9, &[]));
    let (_, picks, _) = btsim_core::physical::choose_attack(&mut b, 0, 1).expect("it has something better to do");
    assert!(!picks[0].push, "{}", picks[0].name);
}

/// CR-CMB2-PUNCH / -KICK / -PUSH / -CLUB (pp.79-83): a limb whose weapons fired this turn cannot strike, whatever they fired at.
#[test]
fn a_limb_that_fired_at_a_hex_cannot_strike() {
    use btsim_core::attack_resolution::{DeclChoice, RangedBot, SideReport};
    use btsim_core::battle::UnitId;
    use btsim_core::hex_attack::HexChoice;
    use btsim_core::split_fire::Aim;
    struct Shooter {
        weapon: usize,
        hex: Option<String>,
    }
    impl RangedBot for Shooter {
        fn target_of(&mut self, _b: &mut Battle, a: UnitId) -> Option<UnitId> {
            if a == 0 { Some(1) } else { None }
        }
        fn aim_of(&mut self, _b: &mut Battle, a: UnitId) -> Option<Aim> {
            if a != 0 {
                return None;
            }
            Some(self.hex.clone().map_or(Aim::Unit(1), Aim::Hex))
        }
        fn hex_declaration(&mut self, _b: &mut Battle, _c: &btsim_core::hex_attack::HexCtx) -> HexChoice {
            HexChoice { weapons: vec![self.weapon], twist: None }
        }
        fn choose(&mut self, b: &mut Battle, c: &btsim_core::attack_resolution::DeclCtx, _p: &mut btsim_core::fire_modes::Planner, a: UnitId, _t: UnitId) -> DeclChoice {
            let act = btsim_core::arcs::current_action(&b.units[a]);
            let key = c.arc_choices.iter().find(|(_, x)| *x == act).unwrap_or(&c.arc_choices[0]).0.clone();
            DeclChoice { weapons: vec![self.weapon], exp_dmg: 0.0, weapon_heat: 10, key_torso_arc: key.torso_arc, action: act, phys_names: vec![], phys_value: 0.0, held: Default::default() }
        }
    }
    let _ = SideReport::default();
    let punches = |hex: Option<&str>| {
        let mut b = duel(("Griffin GRF-1N.mtf", "0505", "N"), ("Atlas AS7-K.mtf", "0504", "N"), board(9, 9, &[]));
        let locs = btsim_core::attack_resolution::weapon_locations(&b.units[0]);
        let ppc = btsim_core::damage_resolution::get_weapons(&b.units[0]).into_iter().find(|w| b.units[0].items[*w].name.contains("PPC")).unwrap();
        println!(">> PPC sits in {:?}", locs[&ppc]);
        let mut bot = Shooter { weapon: ppc, hex: hex.map(|s| s.to_string()) };
        let mut reports = btsim_core::attack_resolution::run_ranged_phase(&mut b, &[0, 1], &mut bot);
        assert!(reports[0].weapon_heat >= 10, "the PPC fired");
        struct Nobody;
        impl btsim_core::physical::PhysicalBot for Nobody {
            fn target_of(&mut self, _b: &mut Battle, _a: UnitId) -> Option<UnitId> { None }
            fn choose_physical(&mut self, _b: &mut Battle, _a: UnitId, _t: UnitId) -> Option<(i64, Vec<btsim_core::physical::PhysOption>, btsim_core::mech_state::ArcAction)> { None }
        }
        btsim_core::physical::run_physical_units(&mut b, &[0, 1], &mut reports, &mut Nobody);
        physical_kinds(&mut b, 0, 1).into_iter().filter(|k| k.starts_with("punch")).collect::<Vec<_>>()
    };
    let at_unit = punches(None);
    let at_hex = punches(Some("0502"));
    println!(">> punches after firing at the 'Mech {:?}, after firing at a hex {:?}", at_unit, at_hex);
    assert_eq!(at_hex, at_unit, "the arm that fired the PPC does not punch either way");
    assert_eq!(at_hex.len(), 1);
}

/// CR-CMB2-PHYSICAL-WATER (p.77): Depth 1 partial cover does not apply to an attack on the Punch Location Table from above the water.
#[test]
fn gap_water_cover_against_a_punch() {
    let mut b = duel(("Griffin GRF-1N.mtf", "0505", "N"), ("Atlas AS7-K.mtf", "0504", "N"), board(9, 9, &[wide("0504", 0, json!({"water": ["1"]})), wide("0505", 0, json!({"water": ["1"]}))]));
    let wet = btsim_core::physical::base_tn_for(&b, 0, 1);
    b.board = board(9, 9, &[]);
    b.board_changed();
    let dry = btsim_core::physical::base_tn_for(&b, 0, 1);
    println!(">> punch base number: dry {}, both in Depth 1 {}", dry, wet);
    assert_eq!(wet, dry + 1);
}

/// CR-CMB1-ATTACK-DECLARATION (p.61): leg weapons cannot fire through a hex that gives the FIRING 'Mech partial cover.
#[test]
fn gap_leg_weapons_fire_through_their_own_cover() {
    use btsim_core::attack_resolution as ar;
    use btsim_core::equipment::Slot;
    let shot = |hill: bool| {
        let special = if hill { vec![wide("0504", 1, json!({}))] } else { vec![] };
        let mut b = duel(("Griffin GRF-1N.mtf", "0505", "N"), ("Atlas AS7-K.mtf", "0501", "S"), board(9, 9, &special));
        // the Griffin's PPC moved into its right leg (the engine reads where a weapon sits from the critical slots)
        let ppc = btsim_core::damage_resolution::get_weapons(&b.units[0]).into_iter().find(|w| b.units[0].items[*w].name.contains("PPC")).unwrap();
        for slots in b.units[0].crits.values_mut() {
            for s in slots.iter_mut() {
                if *s == Slot::Item(ppc) {
                    *s = Slot::name("-Empty-");
                }
            }
        }
        b.units[0].crits.get_mut("Right Leg").unwrap()[4] = Slot::Item(ppc);
        assert_eq!(ar::weapon_locations(&b.units[0])[&ppc], vec!["Right Leg".to_string()]);
        ar::weapon_attack_tns(&mut b, 0, 1, &[ppc], false).map(|(t, _, _)| t.into_iter().map(|(_, n)| n).collect::<Vec<_>>())
    };
    let (open, covered) = (shot(false), shot(true));
    println!(">> leg PPC in the open {:?}, behind its own cover {:?}", open, covered);
    assert_eq!(open, covered);
}

/// CR-OTH-PSR-PRONE (p.110): a prone 'Mech ignores piloting rolls made to avoid a fall. A prone 'Mech pushed out by a domino effect still rolls,
/// and on a failure takes falling damage.
#[test]
fn gap_a_prone_mech_falls_again_in_a_domino() {
    let mut falls = 0;
    for seed in 0..12 {
        let mut b = duel(("Griffin GRF-1N.mtf", "0505", "N"), ("Atlas AS7-K.mtf", "0504", "N"), board(9, 9, &[]));
        *b.dice.borrow_mut() = Box::new(PcgDice::new(seed));
        b.units[1].prone = true;
        btsim_core::domino::displace_into_occupied(&mut b, 0, "0504", 0, 0, "test");
        assert!(b.units[1].prone);
        if b.log.lines.iter().any(|l| l.contains("FALL")) {
            falls += 1;
        }
    }
    println!(">> prone 'Mech fell again in {} of 12 dominoes", falls);
    assert!(falls > 0);
}

/// CR-TERR-BREACH-EFFECTS with CR-DMG-LEG-DESTRUCTION (pp.90, 127): a leg breached because its armor is gone counts as destroyed, and a standing
/// 'Mech that loses a leg falls. The engine floods the leg after the phase's piloting rolls, so the 'Mech stays on its feet.
#[test]
fn gap_a_flooded_leg_does_not_drop_the_mech() {
    use btsim_core::pyfmt::Num;
    let mut b = duel(("Griffin GRF-1N.mtf", "0505", "N"), ("Atlas AS7-K.mtf", "0909", "N"), board(9, 9, &[wide("0505", 0, json!({"water": ["1"]}))]));
    btsim_core::piloting_rolls::snapshot_pre_attack_phase(&mut b.units[0]);
    b.units[0].locations.get_mut("Left Leg").unwrap().armor = Num::I(0);
    b.with_piloting(0, |b| btsim_core::piloting_rolls::resolve_attack_phase_psr(b, 0, &[]));
    btsim_core::water::auto_breaches(&mut b, 0); // orchestrator::after_phase
    assert!(b.units[0].locations["Left Leg"].destroyed, "the leg floods and counts as destroyed");
    // the next phase starts from here
    btsim_core::piloting_rolls::snapshot_pre_attack_phase(&mut b.units[0]);
    b.with_piloting(0, |b| btsim_core::piloting_rolls::resolve_attack_phase_psr(b, 0, &[]));
    assert!(!b.units[0].prone, "still standing on one leg");
}

/// CR-HEAT-FIRE and CR-HEAT-OUTSIDE-HEAT-CAP (pp.102-103): fire is an outside heat source, all of them together at most 15 a turn; and a hex set
/// alight in the Ranged Attack Phase does not heat a 'Mech in it before the next turn's Heat Phase.
#[test]
fn gap_fire_heat_is_over_the_cap_and_a_turn_early() {
    let mut b = duel(("Griffin GRF-1N.mtf", "0505", "N"), ("Atlas AS7-K.mtf", "0909", "N"), board(9, 9, &[wide("0505", 0, json!({"woods": ["1"]}))]));
    b.hex_ignition = vec![("0505".to_string(), 4, 0)];
    btsim_core::hex_attack::ignite(&mut b); // the end of this turn's Ranged Attack Phase
    assert_eq!(btsim_core::hex_munitions::fire_heat_phase(&b, 0), 5, "this turn's Heat Phase already adds the 5");
    // and the 5 is added beside the capped outside heat (heat.rs resolve_heat_phase: `outside` is capped, `fire` is a term of its own)
    let mut bots = btsim_core::gladiator_bots::GladiatorBots::default();
    b.units[0].outside_heat = Some(15);
    b.units[0].current_heat = 20;
    btsim_core::heat::resolve_heat_phase(&mut b, &mut bots, 0, 0);
    println!(">> {}", b.log.lines.iter().find(|l| l.contains("[Heat]")).unwrap());
}

/// CR-TERR-EFFECTS-OF-FIRE (p.124): every burning hex counts as light smoke for as long as it burns. Smoke IV in a hex that catches fire
/// afterwards takes the fire's smoke with it when it goes.
#[test]
fn gap_smoke_iv_takes_the_fires_smoke_away() {
    let mut b = duel(("Griffin GRF-1N.mtf", "0909", "N"), ("Atlas AS7-K.mtf", "0101", "N"), board(9, 9, &[wide("0505", 0, json!({"woods": ["1"]}))]));
    btsim_core::hex_munitions::smoke_iv(&mut b, xy("0505"), 1);
    btsim_core::hex_attack::set_fire(&mut b, "0505");
    for t in 1..=3 {
        btsim_core::smoke::end_phase(&mut b, t);
    }
    assert!(b.fires.contains("0505") && b.board.hexes["0505"].smoke.is_none(), "burning with no smoke");
}

/// CR-DMG-DESTROYING-A-MECH (p.99): no ranged weapon left AND immobile (p.49: shut down and unconscious count) is destroyed. The engine asks for both
/// legs to be gone as well.
#[test]
fn gap_a_shut_down_mech_with_no_weapons_is_not_destroyed() {
    let mut b = duel(("Griffin GRF-1N.mtf", "0505", "N"), ("Atlas AS7-K.mtf", "0101", "N"), board(9, 9, &[]));
    for w in btsim_core::damage_resolution::get_weapons(&b.units[0]) {
        for loc in b.units[0].crits.keys().cloned().collect::<Vec<_>>() {
            for i in 0..b.units[0].crits[&loc].len() {
                if b.units[0].crits[&loc][i] == btsim_core::equipment::Slot::Item(w) {
                    btsim_core::damage_resolution::destroy_slot_quietly(&mut b, 0, &loc, i);
                }
            }
        }
    }
    assert!(btsim_core::damage_resolution::get_weapons(&b.units[0]).is_empty());
    b.units[0].shutdown = true;
    assert!(btsim_core::mech_state::is_immobile(&b.units[0]) && !b.is_destroyed(0));
}

/// CR-PLAY-TARGET-NUMBER and the heat tables (pp.72, 103): what the tables say, number by number.
#[test]
fn heat_scale_matches_the_sheet() {
    use btsim_core::heat;
    let mp: Vec<i64> = (0..=35).map(heat::mp_penalty_for).collect();
    let fire: Vec<i64> = (0..=35).map(heat::fire_modifier_for).collect();
    for h in 0..=35usize {
        assert_eq!(mp[h], [5, 10, 15, 20, 25].iter().filter(|t| h >= **t).count() as i64, "MP at {}", h);
        assert_eq!(fire[h], [8, 13, 17, 24].iter().filter(|t| h >= **t).count() as i64, "to hit at {}", h);
    }
}

/// CR-CMB2-AUTO-HIT-MISS (p.72): 2 or less always hits, 13 or more never does.
#[test]
fn two_always_hits_thirteen_never() {
    use btsim_core::combat::hit_probability;
    assert_eq!(hit_probability(2), 1.0);
    assert_eq!(hit_probability(-3), 1.0);
    assert_eq!(hit_probability(13), 0.0);
    assert!((hit_probability(8) - 15.0 / 36.0).abs() < 1e-9);
}

/// Two against two (red 0 and 1, blue 2 and 3) from the reference scenarios, on open level ground.
fn two_on_two() -> Battle {
    let zip = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    let dir = std::env::temp_dir().join(format!("core_cert_{}_{:?}", std::process::id(), std::thread::current().id()).replace(['(', ')'], ""));
    assert!(std::process::Command::new("unzip").args(["-qo", zip.to_str().unwrap(), "hy_2v2_grass/*", "-d", dir.to_str().unwrap()]).status().unwrap().success());
    let mut b = Scenario::load(&dir.join("hy_2v2_grass")).battle(Box::new(PcgDice::new(3)));
    b.board = board(16, 16, &[]);
    b.board_changed();
    for (u, h) in ["0505", "0705", "0510", "1010"].iter().enumerate() {
        b.units[u].hex = Some(h.to_string());
    }
    b
}

/// CR-WEQ1-NARC-BEACON / CR-WEQ1-POD-HOMING (pp.188, 193): Narc-equipped missiles home on the pod whoever fires them.
#[test]
fn a_friends_narc_pod_helps() {
    let mut b = two_on_two();
    let owner = b.units[1].side_name.clone().unwrap();
    assert_eq!(b.units[0].team, b.units[1].team);
    b.units[2].narc_pods.push(btsim_core::mech_state::NarcPod { kind: "homing".into(), effective: true, location: "Center Torso".into(), owner });
    let w = btsim_core::damage_resolution::get_weapons(&b.units[0]).into_iter().find(|w| b.units[0].items[*w].name.contains("LRM")).unwrap();
    let mine = btsim_core::electronics::control_for(&mut b, 0, w, 2, "narc");
    assert_eq!((mine.tn, mine.cluster), (-1, 2), "the friend's pod marks the target for the whole team");
    b.units[2].narc_pods[0].kind = "haywire".into();
    assert_eq!(btsim_core::electronics::control_for(&mut b, 0, w, 2, "narc").tn, 0, "only a homing pod does");
    b.units[2].narc_pods[0].kind = "homing".into();
    b.units[2].narc_pods[0].owner = b.units[3].side_name.clone().unwrap();
    assert_eq!(btsim_core::electronics::control_for(&mut b, 0, w, 2, "narc").tn, 0, "another team's pod does not");
    b.units[2].narc_pods[0].owner = b.units[0].side_name.clone().unwrap();
    let own = btsim_core::electronics::control_for(&mut b, 0, w, 2, "narc");
    assert_eq!((own.tn, own.cluster), (-1, 2), "its own pod does");
}

/// CR-WEQ1-STREAK-LRM (p.187): the lock is lost with the attacker or the target inside any hostile Angel ECM's radius.
#[test]
fn any_angel_ecm_field_stops_a_streak() {
    let mut b = two_on_two();
    let w = btsim_core::damage_resolution::get_weapons(&b.units[0]).into_iter().find(|w| b.units[0].items[*w].name.contains("LRM")).unwrap();
    b.units[0].items[w].name = "CLStreakLRM10".into();
    b.units[0].items[w].canonical = None;
    for (carrier, lock) in [(2, false), (3, false)] {
        let id = b.units[carrier].items.len() - 1;
        let kept = (b.units[carrier].items[id].name.clone(), b.units[carrier].items[id].category.clone());
        b.units[carrier].items[id].name = "Angel ECM Suite".into();
        b.units[carrier].items[id].category = Some("equipment".into());
        b.units[carrier].ecm_suites = vec![id];
        b.units[3].hex = Some("0511".into());
        assert!(btsim_core::electronics::angel_field(&b.units[carrier]));
        assert_eq!(btsim_core::electronics::control_for(&mut b, 0, w, 2, "standard").streak_lock, lock, "Angel on unit {}", carrier);
        // the attacker alone inside the field, then nobody
        for (h, in_field) in [("0307", true), ("1515", false)] {
            b.units[2].hex = Some(if carrier == 2 { h } else { "0515" }.to_string());
            b.units[3].hex = Some(if carrier == 3 { h } else { "1501" }.to_string());
            assert_eq!(btsim_core::electronics::control_for(&mut b, 0, w, if carrier == 2 { 3 } else { 2 }, "standard").streak_lock, !in_field, "Angel on unit {} at {}", carrier, h);
        }
        b.units[2].hex = Some("0510".into());
        // a standard suite never does
        b.units[3].hex = Some("0511".into());
        b.units[carrier].items[id].name = "Guardian ECM Suite".into();
        assert!(btsim_core::electronics::control_for(&mut b, 0, w, 2, "standard").streak_lock);
        b.units[carrier].ecm_suites.clear();
        (b.units[carrier].items[id].name, b.units[carrier].items[id].category) = kept;
    }
}

/// CR-WEQ2-STANDARD-ACTIVE-PROBES / CR-WEQ2-BLOODHOUND-PROBE (p.197): the probe or its target inside any hostile ECM field; a Bloodhound only in an
/// Angel one.
#[test]
fn any_ecm_field_blinds_a_probe() {
    let mut b = two_on_two();
    b.board = board(16, 16, &[]);
    btsim_core::smoke::add(&mut b, "0507", btsim_core::smoke::LIGHT, 9, "test");
    b.board_changed();
    let h = btsim_core::attack_resolution::standing();
    let trace = btsim_core::los::trace_los_path(xy("0505"), xy("0510"), &b.board, h, h).unwrap();
    let w = btsim_core::damage_resolution::get_weapons(&b.units[0])[0];
    let id = b.units[3].items.len() - 1;
    b.units[3].items[id].category = Some("equipment".into());
    b.units[3].ecm_suites = vec![id];
    for (probe, suite, field, sees) in [
        ("Beagle Active Probe", "Guardian ECM Suite", "1515", true),
        ("Beagle Active Probe", "Guardian ECM Suite", "0512", false),
        ("Beagle Active Probe", "Guardian ECM Suite", "0502", false),
        ("Bloodhound Active Probe", "Guardian ECM Suite", "0512", true),
        ("Bloodhound Active Probe", "Angel ECM Suite", "0512", false),
    ] {
        b.units[0].items[w].name = probe.into();
        b.units[3].items[id].name = suite.into();
        b.units[3].hex = Some(field.into());
        let relief = btsim_core::smoke::probe_relief(&b, 0, 2, &trace);
        assert_eq!(relief > 0, sees, "{} with a neighbour's {} at {}: {}", probe, suite, field, relief);
    }
}

/// CR-WEQ1-SILVER-BULLET-GAUSS (p.184): a Cluster weapon of size 15, one point a pellet.
#[test]
fn silver_bullets_hit_as_fifteen_pellets() {
    let mut b = duel(("Griffin GRF-1N.mtf", "0505", "N"), ("Atlas AS7-K.mtf", "0504", "N"), board(9, 9, &[]));
    let w = btsim_core::damage_resolution::get_weapons(&b.units[0])[0];
    let row = b.db.lookup_equipment("ISSBGR").expect("the weapon is in the data").0.clone();
    let it = &mut b.units[0].items[w];
    it.name = "ISSBGR".into();
    it.canonical = None;
    it.memo = Default::default();
    it.damage_type = row["damage_type"].as_str().map(|s| s.to_string());
    it.damage_per_shot = row["damage_per_shot"].as_i64();
    it.rack_size = None;
    use btsim_core::fire_modes as fm;
    let plan = fm::ShotPlan::plain();
    assert_eq!((fm::column(&mut b, 0, w, &plan), fm::damage_per(&mut b, 0, w, &plan), fm::grouping(&mut b, 0, w, &plan)), (Some(15), Some(1), 1), "C1/15");
    assert!(!fm::aimable(&mut b, 0, w, &plan), "a Cluster weapon makes no aimed shot (p.70)");
    assert_eq!(btsim_core::weapon_rules::weapon_tn_modifier(&mut b, 0, w, None), -1);
    assert!(btsim_core::weapon_rules::targeting_computer_eligible(&mut b, 0, w), "still a direct-fire ballistic weapon");
}

/// CR-WEQ1-TYPE-AE (p.181): only units on the struck hex's level or one above, or whose line-of-sight level reaches it; never submerged ones.
#[test]
fn gap_a_blast_reaches_every_level_and_under_water() {
    for (level, water) in [(4, None), (-4, None), (0, Some("4"))] {
        let f = match water { Some(d) => json!({"water": [d]}), None => json!({}) };
        let mut b = duel(("Griffin GRF-1N.mtf", "0101", "N"), ("Atlas AS7-K.mtf", "0504", "N"), board(9, 9, &[wide("0504", level, f)]));
        let before: f64 = b.units[1].locations.values().map(|l| l.armor.f()).sum();
        btsim_core::artillery::area_strike(&mut b, xy("0509"), xy("0505"), 20, 10, None);
        let after: f64 = b.units[1].locations.values().map(|l| l.armor.f()).sum();
        assert!(after < before, "level {} water {:?}: the splash still lands", level, water);
    }
}

/// CR-WEQ1-ARROW-IV-SMOKE (p.190): the smoke works from the phase after the one it lands in.
#[test]
fn gap_smoke_rounds_hide_units_in_the_phase_they_land() {
    let mut b = duel(("Griffin GRF-1N.mtf", "0509", "N"), ("Atlas AS7-K.mtf", "0501", "N"), board(9, 9, &[]));
    let clear = btsim_core::los::trace_los_path(xy("0509"), xy("0501"), &b.board, btsim_core::attack_resolution::standing(), btsim_core::attack_resolution::standing()).unwrap().result.modifier;
    btsim_core::hex_munitions::smoke_iv(&mut b, xy("0505"), 1);
    let now = btsim_core::los::trace_los_path(xy("0509"), xy("0501"), &b.board, btsim_core::attack_resolution::standing(), btsim_core::attack_resolution::standing()).unwrap().result;
    assert!(!now.los || now.modifier > clear, "it counts at once");
}

/// CR-PLAY-UNEQUAL-NUMBERS (p.41): the book's two worked examples, side by side with the order the engine hands out.
#[test]
fn unequal_numbers_examples() {
    use btsim_core::forces::Activation;
    let runs = |small: usize, large: usize| -> Vec<(char, usize)> {
        let mut b = duel(("Griffin GRF-1N.mtf", "0101", "S"), ("Atlas AS7-K.mtf", "0909", "N"), board(9, 9, &[]));
        let one = b.units[0].clone();
        b.units.clear();
        for i in 0..small + large {
            let mut u = one.clone();
            u.team = Some(if i < small { "B" } else { "A" }.to_string());
            u.hex = Some("0101".into());
            b.units.push(u);
        }
        let mut act = Activation::new(&mut b, &["B".to_string(), "A".to_string()], |_| true);
        let mut out: Vec<(char, usize)> = Vec::new();
        while let Some(u) = act.next(&mut b, &mut |_, c| c[0]) {
            let t = if u < small { 'B' } else { 'A' };
            match out.last_mut() {
                Some(l) if l.0 == t => l.1 += 1,
                _ => out.push((t, 1)),
            }
        }
        out
    };
    // the larger side's picks after each single pick of the smaller side
    let large = |r: Vec<(char, usize)>| r.iter().filter(|x| x.0 == 'A').map(|x| x.1).collect::<Vec<_>>();
    assert_eq!(large(runs(10, 18)), vec![2, 2, 2, 2, 2, 2, 2, 2, 1, 1]);
    assert_eq!(large(runs(5, 14)), vec![3, 3, 3, 3, 2]);
}

/// CR-CMB1-FIRING-WHILE-PRONE (p.67) and CR-APX-QUAD-FIRING-PRONE (p.238): the player chooses the arm (a quad short of a leg: the leg) it props itself
/// up on. No weapon there, or in the legs, fires; everything else does.
#[test]
fn the_player_picks_the_propping_limb() {
    use btsim_core::attack_resolution::{prone_fire, prop_limb, prop_limbs, weapon_locations};
    let mut b = duel(("Griffin GRF-1N.mtf", "0505", "N"), ("Atlas AS7-K.mtf", "0504", "N"), board(9, 9, &[]));
    let ppc = btsim_core::damage_resolution::get_weapons(&b.units[0]).into_iter().find(|w| b.units[0].items[*w].name.contains("PPC")).unwrap();
    let gun = weapon_locations(&b.units[0])[&ppc][0].clone();
    let other = if gun == "Right Arm" { "Left Arm" } else { "Right Arm" }.to_string();
    assert!(prop_limbs(&b, 0).is_empty(), "a standing 'Mech props on nothing");
    b.units[0].prone = true;
    assert_eq!(prop_limbs(&b, 0).len(), 2);
    assert_eq!(prop_limb(&b, 0), Some(other.clone()), "left to the engine: the arm with nothing to lose");
    let name = b.units[0].side_name.clone().unwrap();
    b.player.unit_mut(&name).prop = Some(gun.clone());
    assert_eq!(prop_limb(&b, 0), Some(gun.clone()));
    let (tn, out) = prone_fire(&b, 0).unwrap();
    assert!(tn == 2 && out.contains(&ppc), "the PPC's arm holds the 'Mech up, so the PPC cannot fire");
    b.player.unit_mut(&name).prop = Some(other);
    assert!(!prone_fire(&b, 0).unwrap().1.contains(&ppc));
    // a pick it can no longer keep falls back to the arm that is left; with none it cannot fire
    b.units[0].locations.get_mut(if gun == "Right Arm" { "Left Arm" } else { "Right Arm" }).unwrap().destroyed = true;
    assert_eq!(prop_limb(&b, 0), Some(gun.clone()));
    b.units[0].locations.get_mut(gun.as_str()).unwrap().destroyed = true;
    assert!(prone_fire(&b, 0).is_none());
}
