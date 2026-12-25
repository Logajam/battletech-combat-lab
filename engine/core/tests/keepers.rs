//! KEEPERS: features the owner asked for that must not quietly disappear (INTEGRATION__KEEPERS.md; the owner, 2026-12-08: features kept
//! vanishing, e.g. TAG at the ground was lost when the artillery code changed and had to be built twice).
//!
//! Each test here pins ONE promise, played the way a person meets it, and is listed in INTEGRATION__KEEPERS.md with the owner's words and a
//! fingerprint of its body. `tests/check_keepers.py` fails when a keeper's body changes or the test goes missing: a keeper that fails is
//! a question for the owner (was the feature lost by mistake, or has he changed his mind?), never a test to loosen. A keeper never skips
//! itself: when its setup is missing it FAILS, so a broken scenario cannot pass as a kept promise.
//!
//! Input: the `cov_arrow_tag` scenario (engine/reference/scenarios.zip): Blue, a Patriot PKM-2C with a TAG and an Arrow IV (standard
//! rounds); Red 1, a Legionnaire LGN-2XA with an Arrow IV carrying homing rounds; Red 2, a Hermes II. A flat 16 x 17 board.
use btsim_core::attack_resolution::{DeclChoice, DeclCtx, SideReport};
use btsim_core::battle::{Battle, UnitId};
use btsim_core::dice::PcgDice;
use btsim_core::fire_modes::Planner;
use btsim_core::gladiator_bots::GladiatorBots;
use btsim_core::hex_attack::{self, HexChoice};
use btsim_core::human_bots::{Controller, HumanBots, PassThrough, PhysicalChoice};
use btsim_core::orchestrator::{BotSet, PathGate};
use btsim_core::ranged_combat::Pick;
use btsim_core::scenario::Scenario;
use btsim_core::{artillery, damage_resolution, fire_modes, tag, weapon_profiles};
use std::path::PathBuf;

/// The `cov_arrow_tag` battle on dice `seed`, every unit standing still and facing north.
fn arrow_tag(seed: u64) -> Battle {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("reference").join("scenarios.zip");
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let dir = std::env::temp_dir().join(format!("keepers_{}_{}", std::process::id(), N.fetch_add(1, std::sync::atomic::Ordering::SeqCst)));
    assert!(std::process::Command::new("unzip").args(["-qo", root.to_str().unwrap(), "cov_arrow_tag/*", "-d", dir.to_str().unwrap()]).status().unwrap().success(), "unzip failed");
    let mut b = Scenario::load(&dir.join("cov_arrow_tag")).battle(Box::new(PcgDice::new(seed)));
    for u in 0..b.units.len() {
        b.units[u].move_mode = "Stand Still".into();
        b.units[u].facing = "N".into();
    }
    b
}

/// The unit's first Arrow IV launcher (a keeper fails if it has none).
fn arrow_of(b: &mut Battle, u: UnitId) -> usize {
    let ws = damage_resolution::get_weapons(&b.units[u]);
    ws.into_iter().find(|&w| weapon_profiles::is_arrow(b, u, w)).unwrap_or_else(|| panic!("unit {} has no Arrow IV: the scenario changed", u))
}

/// A person who, in the TAG step, designates the first bare hex the engine offers (as the play page sends `{hex}`: play_session.rs `tag`).
struct TagsTheGround {
    asked: usize,
}

impl Controller for TagsTheGround {
    fn tag(&mut self, b: &mut Battle, attacker: UnitId, _cands: &[tag::TagCandidate]) -> Option<(UnitId, &'static str)> {
        self.asked += 1;
        let first = tag::hex_targets(b, attacker).into_iter().next().map(|h| h.hex);
        b.tag_hex_pick = first;
        None
    }
    // every other question: the normal bot's answer
    fn move_order(&mut self, b: &mut Battle, c: &[UnitId], inner: &mut GladiatorBots) -> UnitId {
        PassThrough.move_order(b, c, inner)
    }
    fn movement(&mut self, b: &mut Battle, m: UnitId, o: UnitId, first: bool, s: Option<i64>, e: Option<&[String]>, inner: &mut GladiatorBots) -> (Option<Pick>, String, PathGate) {
        PassThrough.movement(b, m, o, first, s, e, inner)
    }
    fn target(&mut self, b: &mut Battle, a: UnitId, inner: &mut GladiatorBots) -> Option<UnitId> {
        PassThrough.target(b, a, inner)
    }
    fn declaration(&mut self, b: &mut Battle, ctx: &DeclCtx, p: &mut Planner, a: UnitId, t: UnitId, inner: &mut GladiatorBots) -> DeclChoice {
        PassThrough.declaration(b, ctx, p, a, t, inner)
    }
    fn physical(&mut self, b: &mut Battle, a: UnitId, t: UnitId, inner: &mut GladiatorBots) -> PhysicalChoice {
        PassThrough.physical(b, a, t, inner)
    }
}

/// K1 (the owner, 2026-12-07; built twice): a person's TAG can designate an EMPTY hex when the team has artillery, even with no enemy to TAG.
/// The TAG step must not be skipped for want of an enemy (the second bug of 2026-12-07), the roll is made, and a hit leaves the hex spotted
/// and designated, so a homing round finds it.
#[test]
fn keeper_k1_a_person_tags_an_empty_hex() {
    let mut hits = 0;
    for seed in 1..=30 {
        let mut b = arrow_tag(seed);
        let a = b.unit_index("Blue");
        b.units[a].hex = Some("0812".into());
        for u in 0..b.units.len() {
            if u != a {
                b.units[u].hex = None; // no enemy on the board: nothing to TAG but the ground
            }
        }
        assert!(tag::candidates(&mut b, a).is_empty(), "the test needs no enemy candidate");
        let offered = tag::hex_targets(&mut b, a);
        assert!(!offered.is_empty(), "an Arrow IV on the team makes any hex worth a TAG: no hex offered");
        let hex = offered[0].hex.clone();
        let mut person = HumanBots::new(TagsTheGround { asked: 0 }, [a]);
        let mut target_of = |_: &mut Battle, _: UnitId| -> Option<UnitId> { None };
        let mut chosen = |b: &mut Battle, u: UnitId, c: &[tag::TagCandidate]| person.choose_tag(b, u, c);
        tag::designation_units(&mut b, &[a], &mut target_of, &mut chosen);
        assert_eq!(person.ctl.asked, 1, "seed {}: the person was not asked the TAG question", seed);
        assert!(b.log.lines.iter().any(|l| l.contains("[TAG]") && l.contains(&hex)), "seed {}: no TAG roll at hex {}", seed, hex);
        if b.hex_spots.iter().any(|s| s.spotter == a && s.hex == hex && s.tag) {
            hits += 1;
            let at = btsim_core::hex_geometry::parse_hex_label(&hex).unwrap();
            let found = artillery::homing_candidates(&mut b, a, at);
            assert!(found.iter().any(|c| c.hex.as_deref() == Some(hex.as_str())), "seed {}: a homing round does not find the TAG'd hex", seed);
        }
    }
    assert!(hits > 0, "30 TAG rolls at an empty hex and not one hit");
}

/// K2 (the owner, 2026-12-03 "Artillery usually can't target units"; 2026-12-06): an Arrow IV never plans a shot at a UNIT; the one exception is
/// a homing round at a unit a friendly TAG designated (the bots' shortcut, fire_modes.rs `kind_options`).
#[test]
fn keeper_k2_artillery_does_not_target_units() {
    let mut b = arrow_tag(1);
    let blue = b.unit_index("Blue");
    let red = b.unit_index("Red 1");
    let w_blue = arrow_of(&mut b, blue);
    let w_red = arrow_of(&mut b, red);
    assert!(fire_modes::kind_options(&mut b, blue, w_blue, red).is_empty(), "a standard Arrow IV round offered against a unit");
    assert!(fire_modes::kind_options(&mut b, red, w_red, blue).is_empty(), "an Arrow IV offered against an undesignated unit");
    b.units[blue].tag_designated = Some("mech".into());
    let plans = fire_modes::kind_options(&mut b, red, w_red, blue);
    assert!(!plans.is_empty() && plans.iter().all(|p| p.munition() == "homing"), "at a designated unit only the homing round: {:?}", plans.iter().map(|p| p.munition().to_string()).collect::<Vec<_>>());
}

/// K3 (the owner, 2026-12-03; confirmed working 2026-12-07): an Arrow IV at a hex 18 or more hexes away is a DISTANT shot: announced now,
/// it lands on the next turn (Core p.182), whatever round it carries.
#[test]
fn keeper_k3_an_arrow_iv_at_18_hexes_lands_next_turn() {
    let mut b = arrow_tag(5);
    let a = b.unit_index("Blue");
    for u in 0..b.units.len() {
        if u != a {
            b.units[u].hex = None;
        }
    }
    // a flat, open field, so only the distance decides (the scenario's board has hills)
    for h in b.board.hexes.values_mut() {
        h.level = 0;
        h.features.0.clear();
    }
    b.board_changed();
    b.units[a].hex = Some("0817".into());
    let from = btsim_core::hex_geometry::parse_hex_label("0817").unwrap();
    let w = arrow_of(&mut b, a);
    let mut keys: Vec<String> = b.board.hexes.keys().cloned().collect();
    keys.sort();
    let far = keys
        .iter()
        .find(|k| btsim_core::los::hex_distance(from, btsim_core::hex_geometry::parse_hex_label(k).unwrap()) >= artillery::DISTANT_MIN && hex_attack::in_forward_arc(&mut b, a, k))
        .cloned()
        .expect("the board has no hex 18+ away in the launcher's arc: the scenario changed");
    let ctx = hex_attack::prepare(&mut b, a, &far, false).expect("a distant hex in line of sight can be targeted");
    let round = hex_attack::chosen_round(&mut b, a, w).expect("the launcher has a round");
    assert_eq!(hex_attack::effective_round(&mut b, &ctx, w, &round).plan.kind, "distant", "18+ hexes is the distant shot");
    assert!(hex_attack::weapon_tn(&mut b, &ctx, w, &round).is_ok(), "the distant shot was refused: {:?}", hex_attack::weapon_tn(&mut b, &ctx, w, &round));
    let mut rep = SideReport::default();
    let fired = hex_attack::fire(&mut b, &ctx, &HexChoice { weapons: vec![w], twist: None }, &mut rep);
    assert_eq!(fired, vec![w], "the launcher did not fire");
    assert_eq!(b.pending_artillery.len(), 1, "the distant shot is announced and waits");
    let turn = b.units[a].turn_number;
    artillery::resolve_pending(&mut b, turn);
    assert_eq!(b.pending_artillery.len(), 1, "it must not land on the turn it was fired");
    artillery::resolve_pending(&mut b, turn + 1);
    assert!(b.pending_artillery.is_empty(), "it lands on the next turn");
    assert!(b.log.lines.iter().any(|l| l.contains("[Artillery]") && l.contains("distant")), "the landing is in the log");
}

/// A person who, in the TAG step, takes the first TORSO TWIST that brings an enemy into reach and TAGs it (as the play page sends
/// `{target, aim, twist}`: play_session.rs `tag` declares the twist with `tag::declare_stance`, then the roll is made).
struct TwistsForTag {
    asked: usize,
    twisted: Option<i64>,
}

impl Controller for TwistsForTag {
    fn tag(&mut self, b: &mut Battle, attacker: UnitId, _cands: &[tag::TagCandidate]) -> Option<(UnitId, &'static str)> {
        self.asked += 1;
        let st = tag::twist_stances(b, attacker).into_iter().find(|s| !s.action.flip && s.cands.iter().any(|c| c.tn_mech.is_some()))?;
        tag::declare_stance(b, attacker, &st.action);
        self.twisted = Some(st.action.twist);
        st.cands.iter().find(|c| c.tn_mech.is_some()).map(|c| (c.target, "mech"))
    }
    fn move_order(&mut self, b: &mut Battle, c: &[UnitId], inner: &mut GladiatorBots) -> UnitId {
        PassThrough.move_order(b, c, inner)
    }
    fn movement(&mut self, b: &mut Battle, m: UnitId, o: UnitId, first: bool, s: Option<i64>, e: Option<&[String]>, inner: &mut GladiatorBots) -> (Option<Pick>, String, PathGate) {
        PassThrough.movement(b, m, o, first, s, e, inner)
    }
    fn target(&mut self, b: &mut Battle, a: UnitId, inner: &mut GladiatorBots) -> Option<UnitId> {
        PassThrough.target(b, a, inner)
    }
    fn declaration(&mut self, b: &mut Battle, ctx: &DeclCtx, p: &mut Planner, a: UnitId, t: UnitId, inner: &mut GladiatorBots) -> DeclChoice {
        PassThrough.declaration(b, ctx, p, a, t, inner)
    }
    fn physical(&mut self, b: &mut Battle, a: UnitId, t: UnitId, inner: &mut GladiatorBots) -> PhysicalChoice {
        PassThrough.physical(b, a, t, inner)
    }
}

/// The Patriot (Blue, a TAG) alone with the Hermes II (Red 2) on a flat, open field, the Hermes placed beside it: outside its forward arc as it
/// stands, inside it with a one-hexside torso twist. Returns (battle, Blue, Red 2).
fn enemy_beside_the_tag(seed: u64) -> (Battle, UnitId, UnitId) {
    let mut b = arrow_tag(seed);
    let a = b.unit_index("Blue");
    let t = b.unit_index("Red 2");
    for u in 0..b.units.len() {
        if u != a && u != t {
            b.units[u].hex = None;
        }
    }
    for h in b.board.hexes.values_mut() {
        h.level = 0;
        h.features.0.clear();
    }
    b.board_changed();
    b.units[a].hex = Some("0809".into());
    let mut keys: Vec<String> = b.board.hexes.keys().cloned().collect();
    keys.sort();
    for k in keys {
        if k == "0809" {
            continue;
        }
        b.units[t].hex = Some(k.clone());
        if tag::candidates(&mut b, a).is_empty() && tag::twist_stances(&mut b, a).iter().any(|s| !s.action.flip && s.cands.iter().any(|c| c.target == t && c.tn_mech.is_some())) {
            return (b, a, t);
        }
    }
    panic!("no hex beside the Patriot needs a twist for its TAG: the scenario changed");
}

/// K11 (the owner, 2026-12-12: "P34 is just a build", Core p.53): a person may torso-twist (or flip the arms) just before firing TAG, so an enemy
/// outside the forward arc can be TAG'd, and that twist then stands for the rest of the turn (no other twist or flip). The bots TAG as they stand.
#[test]
fn keeper_k11_a_person_twists_before_tag() {
    let mut rolled = 0;
    for seed in 1..=10 {
        let (mut b, a, t) = enemy_beside_the_tag(seed);
        let mut person = HumanBots::new(TwistsForTag { asked: 0, twisted: None }, [a]);
        let mut target_of = |_: &mut Battle, _: UnitId| -> Option<UnitId> { None };
        let mut chosen = |b: &mut Battle, u: UnitId, c: &[tag::TagCandidate]| person.choose_tag(b, u, c);
        tag::designation_units(&mut b, &[a], &mut target_of, &mut chosen);
        assert_eq!(person.ctl.asked, 1, "seed {}: nothing in reach as it stands, but a twist reaches the enemy: the person must be asked", seed);
        let tw = person.ctl.twisted.expect("the person was offered no twist that reaches the enemy");
        let t_name = b.units[t].side_name.clone().unwrap();
        assert!(b.log.lines.iter().any(|l| l.contains("[TAG]") && l.contains("before firing TAG")), "seed {}: the twist is not in the log", seed);
        assert!(b.log.lines.iter().any(|l| l.contains("[TAG]") && l.contains(&t_name) && l.contains("rolled")), "seed {}: no TAG roll at the enemy beside it", seed);
        rolled += 1;
        let m = &b.units[a];
        assert_eq!(btsim_core::arcs::current_action(m).twist, tw, "seed {}: the twist does not stand after the TAG", seed);
        let later = btsim_core::arcs::arc_options(m, "ranged");
        assert!(later.iter().all(|x| x.twist == tw && !x.flip), "seed {}: after a twist for TAG the unit may still twist or flip again: {:?}", seed, later);
        // a bot's unit in the same spot: no twist, the TAG is not made at the enemy beside it
        let (mut b, a, t) = enemy_beside_the_tag(seed);
        let mut bot_target = |_: &mut Battle, _: UnitId| -> Option<UnitId> { Some(t) };
        let mut gb = GladiatorBots;
        let mut bot_chosen = |b: &mut Battle, u: UnitId, c: &[tag::TagCandidate]| gb.choose_tag(b, u, c);
        tag::designation_units(&mut b, &[a], &mut bot_target, &mut bot_chosen);
        assert_eq!(btsim_core::arcs::current_action(&b.units[a]).twist, 0, "seed {}: a bot twisted for its TAG", seed);
    }
    assert!(rolled > 0);
}
