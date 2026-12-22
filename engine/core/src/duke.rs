//! DUKE, the sixth bot: a translation of the rule-based bot of MakaMek by Anton Makarevich
//! (github.com/anton-makarevich/MakaMek, `src/MakaMek.Bots`, read at commit 17ae50d; GPL-3.0, the same licence as this project;
//! credit in CREDITS.md). This translation is GPL v3 or later, as the whole project. Its author gave permission for the port and says
//! the bot is not derived from MegaMek's Princess. The owner, 2026-12-19: "We have permission to kidnap makamek's bot ... Still
//! waiting on a name for it, but start making a translation into our code." Its creator named it Duke (the owner, 2026-12-19:
//! "Creator names it Duke. Give it configuration toggles like princess. Default .5 works."). MakaMek's LLM bot (`MakaMek.Tools`) is
//! not part of this.
//!
//! Only MakaMek's DECISIONS are translated, as close to its code as the engine allows (the owner, 2026-12-19: "Lets keep it code
//! compliant with the original as much as possible"). Every rule under them (paths, to-hit numbers, arcs, line of sight, heat, water,
//! cover, and the attacks themselves) is this project's engine, as for the other bots.
//!
//! MOVEMENT (MakaMek `MovementEngine`, `MovementPathPlanner`, `TacticalEvaluator`). Every spot the unit can reach (walk, run or jump,
//! each hex at each facing, the longest path there: `move_options::reduced_options`) is scored against every enemy where it stands now
//! (an enemy that has yet to move counts as standing still):
//! - OFFENSIVE: for each enemy, the best torso twist's chance to hit x damage of every weapon that could fire at it, added up (no heat
//!   limit), times the arc bonus of the side it would hit; summed over the enemies.
//!   DAMAGE is MakaMek's: a weapon's whole damage (an LRM 20 counts 20, as if every missile hit), not the cluster table's average.
//! - DEFENSIVE: for each enemy, its chance to hit x damage of every weapon it could fire back, added up, times the arc bonus of the side
//!   of this unit it would hit; summed over the enemies.
//! - ARC BONUS (`FiringArcExtensions.GetArcMultiplier`): rear 2, either side 1.5, front 1.
//!
//! The spot with the FEWEST ENEMIES IN ITS REAR ARC wins; among those, the highest  A x offensive - (1 - A) x defensive  (A = the
//! team's aggressiveness, 0 = fully cautious, 1 = fully aggressive); then the path that moves more hexes; then walk before run before
//! jump.
//!
//! SETTINGS (the team's Configure window; MakaMek's own values are the defaults): `DUKE_BEHAVIOR` sliders 0-10: aggressiveness
//! (A = slider / 10; MakaMek's slider, 5 = 0.5 by the owner's call), heat limit (5) and ammo thrift (3, the 3 of 3 / (shots + 3));
//! `DUKE_REAR_ARC_FIRST` (on: the rear-arc count decides first; off: it is ignored) and `DUKE_FLANK_BONUS` (on: the arc bonus
//! above; off: every side counts 1).
//!
//! WHICH UNIT MOVES NEXT (`UnitPriorityCalculator`): by role (`GetTacticalRole`): an LRM boat (20 or more LRM tubes) 90, a scout
//! (walk 6+) 20, a brawler (walk under 4) 30, a jumper (walk 4-5 with jump jets) 25, any other 50; +30 when no enemy is left to move,
//! and a brawler -30 while enemies are still to move; a prone unit 0. The highest moves first.
//!
//! FIRING (`WeaponsEngine`, `WeaponSelectionEvaluator`): units declare in roster order (the first that has not declared). The target
//! is the enemy whose best torso twist scores most (the same offensive sum, with the arc bonus). Weapons are taken by chance to hit,
//! then damage, both highest first; one is skipped if it would take the unit's projected heat (heat now + movement heat + other heat
//! this turn + the weapons taken) less its dissipation over the heat limit (5); a weapon that needs ammunition fires only if its
//! chance to hit is at least 3 / (shots left + 3).
//!
//! SHUTTING DOWN (`EndPhaseEngine`), through the voluntary shutdown a person has (Core p.105, `heat.rs` `overheat_checks`; the owner,
//! 2026-12-19: "We have a shutdown button for humans, may as well let the bot use it."): after the heat is counted, a running Duke at
//! heat 25 or more, or 23 or more with ammunition left, shuts down; a shut-down Duke tries to restart only when the roll is automatic
//! (heat under 14) or needs 7 or less (a 50% chance or better), and otherwise stays shut down. A Duke shut down by heat follows the same
//! restart rule (MakaMek's applies to every shut-down unit).
//!
//! WHERE IT DIFFERS FROM MAKAMEK, on purpose or because the engine differs (say so here when changing it):
//! - Deployment is the engine's own (MakaMek's bot deploys on a random edge hex, facing the nearest enemy).
//! - The side an attack hits is the book's attack direction (Core p.73), where MakaMek reads its firing arcs; a hexside on the edge
//!   of an arc may count a different bonus.
//! - The enemy's return fire may use its own torso twist (MakaMek counts its facing only); partial cover's leg hits are discounted
//!   (Core p.66), as for every non-Princess bot.
//! - (Not a difference: no physical attacks, as in MakaMek, whose physical tactics are planned but not built, and so no club picked up
//!   either, `clubs::maybe_pick_up`. The owner, 2026-12-19: "Lets keep it code compliant with the original as much as possible. So no
//!   physical attacks.")
//! - Spotting and TAG: MakaMek's bot does neither; this one spots for no one and leaves TAG to the engine's placeholder.
//! - Ties MakaMek leaves to the order it found the paths in (an unordered bag) go to the first found.
//! - The unit to move among equal priorities: the first on the roster (MakaMek: the highest unit id, a random GUID).
use crate::move_options::Label;
use crate::arcs::{self, ArcKey, REAR};
use crate::attack_resolution::{weapon_attack_tns, DeclChoice, DeclCtx};
use crate::battle::{Battle, UnitId};
use crate::damage_resolution::get_weapons;
use crate::equipment::ItemId;
use crate::fasthash::HashMap;
use crate::hex_geometry;
use crate::mech_state::{compute_heat_dissipation, compute_jump_mp, compute_walk_mp, ArcAction};
use crate::move_eval::MoveEvaluator;
use crate::move_options::{self, Opt};
use crate::pyfmt::Fx;
use crate::ranged_combat::Pick;

/// The bot's name in a unit's "bot".
pub const BOT_ID: &str = "duke";

// ---- MakaMek's numbers, named -------------------------------------------------------------------------------------------------------
/// `FiringArcExtensions.GetArcMultiplier`
const REAR_BONUS: f64 = 2.0;
const SIDE_BONUS: f64 = 1.5;
/// `WeaponSelectionEvaluator.HeatSelectionThreshold`: the projected heat less dissipation a shot may not go over (the heat-limit
/// slider's default)
const HEAT_THRESHOLD: i64 = 5;
/// `WeaponSelectionEvaluator.AmmoConservationFactor`: an ammo weapon fires at a chance of at least this / (shots left + this) (the
/// ammo-thrift slider's default)
const AMMO_CONSERVATION: f64 = 3.0;
/// MakaMek's aggressiveness slider, 0 to 1: 0.5 (the owner, 2026-12-19: "Default .5 works"; MakaMek's own window starts it at 0)
const AGGRESSIVENESS: f64 = 0.5;
/// `UnitPriorityCalculator` and `GetTacticalRole`
const LRM_BOAT_TUBES: i64 = 20;
const SCOUT_WALK: i64 = 6;
const BRAWLER_WALK_UNDER: i64 = 4;
const PRIORITY_LRM_BOAT: f64 = 90.0;
const PRIORITY_SCOUT: f64 = 20.0;
const PRIORITY_JUMPER: f64 = 25.0;
const PRIORITY_BRAWLER: f64 = 30.0;
const PRIORITY_OTHER: f64 = 50.0;
const MOVING_LAST_BONUS: f64 = 30.0;
const BRAWLER_WAIT: f64 = 30.0;

pub fn is_duke(b: &Battle, u: UnitId) -> bool {
    b.units[u].bot == BOT_ID
}

/// The team's settings (read while the unit's team settings stand in: `team_settings::with_unit`); a setting the file does not carry
/// (an old scenario) plays at MakaMek's value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    /// 0 = fully cautious, 1 = fully aggressive
    pub aggressiveness: f64,
    pub heat_limit: i64,
    pub ammo_thrift: f64,
    pub rear_arc_first: bool,
    pub flank_bonus: bool,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings { aggressiveness: AGGRESSIVENESS, heat_limit: HEAT_THRESHOLD, ammo_thrift: AMMO_CONSERVATION, rear_arc_first: true, flank_bonus: true }
    }
}

pub fn settings(b: &Battle) -> Settings {
    let d = Settings::default();
    let slider = |name: &str| -> Option<i64> { if b.cfg.has("DUKE_BEHAVIOR") { b.cfg.get("DUKE_BEHAVIOR")[name].as_i64().map(|v| v.clamp(0, 10)) } else { None } };
    let switch = |key: &str, default: bool| if b.cfg.has(key) { b.cfg.b(key) } else { default };
    Settings {
        aggressiveness: slider("aggressiveness").map_or(d.aggressiveness, |v| v as f64 / 10.0),
        heat_limit: slider("heat_limit").unwrap_or(d.heat_limit),
        ammo_thrift: slider("ammo_thrift").map_or(d.ammo_thrift, |v| v as f64),
        rear_arc_first: switch("DUKE_REAR_ARC_FIRST", d.rear_arc_first),
        flank_bonus: switch("DUKE_FLANK_BONUS", d.flank_bonus),
    }
}

/// `EndPhaseEngine.ShouldShutdown`: heat 26+ always, 23+ with ammunition, 25+ in any case (so 23+ with ammunition, 25+ without)
const SHUTDOWN_WITH_AMMO: i64 = 23;
const SHUTDOWN_ANY: i64 = 25;
/// `EndPhaseEngine.ShouldAttemptStartup`: a restart is tried at a chance of 50% or better
const RESTART_MIN_CHANCE: f64 = 0.5;

/// Duke's power choice for the Heat Phase's voluntary shutdown (`heat::overheat_checks`; MakaMek's `EndPhaseEngine`): Some(true) shut
/// down, Some(false) restart, None nothing. `was_shut_down`: the unit was shut down before this Heat Phase.
pub fn power_request(b: &Battle, u: UnitId, was_shut_down: bool) -> Option<bool> {
    let m = &b.units[u];
    let heat = m.current_heat;
    if was_shut_down {
        // ShouldAttemptStartup: never with an unconscious pilot or an impossible roll; always when automatic; else at 50% or better
        if crate::mech_state::pilot_unconscious(m) || heat > crate::heat::RESTART_MAX_HEAT {
            return None;
        }
        return match crate::heat::shutdown_avoid_tn(heat) {
            None => Some(false),
            Some(tn) => (crate::combat::hit_probability(tn) >= RESTART_MIN_CHANCE).then_some(false),
        };
    }
    // ShouldShutdown
    let has_ammo = get_weapons(m).into_iter().any(|w| m.items[w].needs_ammo.unwrap_or(false) && !crate::ammo::bins_for(m, w).is_empty());
    (heat >= SHUTDOWN_ANY || (has_ammo && heat >= SHUTDOWN_WITH_AMMO)).then_some(true)
}

/// MakaMek's arc bonus for the side of the target an attack hits (1 for every side with the flank bonus off).
pub fn arc_bonus(side: &str, on: bool) -> f64 {
    if !on {
        return 1.0;
    }
    match side {
        "rear" => REAR_BONUS,
        "left" | "right" => SIDE_BONUS,
        _ => 1.0,
    }
}

fn xy(b: &Battle, u: UnitId) -> Option<(i64, i64)> {
    b.units[u].hex.as_deref().and_then(|h| hex_geometry::parse_hex_label(h).ok())
}

/// The enemies on the map.
fn enemies_on_map(b: &mut Battle, u: UnitId) -> Vec<UnitId> {
    crate::forces::enemies_of(b, u).into_iter().filter(|e| xy(b, *e).is_some()).collect()
}

// ---- which unit moves next -----------------------------------------------------------------------------------------------------------
/// MakaMek's tactical roles (`UnitDataExtensions.GetTacticalRole`), in its order of tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    LrmBoat,
    Scout,
    Brawler,
    Jumper,
    Trooper,
}

pub fn role(b: &Battle, u: UnitId) -> Role {
    let m = &b.units[u];
    // LRM tubes: the missiles of every launcher named LRM (MakaMek: Clusters x ClusterSize of each missile weapon named "LRM")
    let tubes: i64 = get_weapons(m).iter().map(|w| &m.items[*w]).filter(|it| it.name.contains("LRM")).map(|it| it.rack_size.unwrap_or(0)).sum();
    if tubes >= LRM_BOAT_TUBES {
        return Role::LrmBoat;
    }
    let walk = compute_walk_mp(m);
    if walk >= SCOUT_WALK {
        return Role::Scout;
    }
    if walk < BRAWLER_WALK_UNDER {
        return Role::Brawler;
    }
    if compute_jump_mp(m) > 0 {
        return Role::Jumper;
    }
    Role::Trooper
}

/// `UnitPriorityCalculator.CalculatePriority`: the higher moves first.
pub fn move_priority(b: &Battle, u: UnitId, enemies_left_to_move: usize) -> f64 {
    if b.units[u].prone {
        return 0.0; // always last
    }
    let r = role(b, u);
    let mut p = match r {
        Role::LrmBoat => PRIORITY_LRM_BOAT,
        Role::Scout => PRIORITY_SCOUT,
        Role::Jumper => PRIORITY_JUMPER,
        Role::Brawler => PRIORITY_BRAWLER,
        Role::Trooper => PRIORITY_OTHER,
    };
    if enemies_left_to_move == 0 {
        p += MOVING_LAST_BONUS;
    } else if r == Role::Brawler {
        p -= BRAWLER_WAIT;
    }
    p
}

/// The unit to move next, when every candidate is Duke's (None otherwise: the other bots' order).
pub fn move_pick(b: &mut Battle, candidates: &[UnitId]) -> Option<UnitId> {
    if candidates.is_empty() || !candidates.iter().all(|u| is_duke(b, *u)) {
        return None;
    }
    let left = enemies_on_map(b, candidates[0]).into_iter().filter(|e| !b.units[*e].moved_this_turn).count();
    let mut best: Option<(f64, UnitId)> = None;
    for &u in candidates {
        let p = move_priority(b, u, left);
        if best.is_none_or(|(bp, _)| p > bp) {
            best = Some((p, u));
        }
    }
    best.map(|x| x.1)
}

// ---- where to move -------------------------------------------------------------------------------------------------------------------
/// One spot's score (`PositionScore`).
#[derive(Clone, Debug, Default)]
struct Score {
    offensive: f64,
    defensive: f64,
    rear: usize,
}

/// Duke's movement pick (MakaMek's): (pick, note).
pub fn choose_movement(b: &mut Battle, mover: UnitId, other: UnitId, moves_first: bool, standup_mp: Option<i64>, entry_edge: Option<&[String]>, ties: &mut crate::move_select::Ties) -> (Option<Pick>, String) {
    // a unit entering the map from its edge, or with no enemy on the map: the engine's standard move (Gladiator's)
    let foes = enemies_on_map(b, mover);
    if b.units[mover].hex.is_none() || foes.is_empty() {
        return crate::move_select::choose(b, mover, other, moves_first, standup_mp, entry_edge, ties);
    }
    let mut exclude = move_options::occupied_hexes(b, mover, other);
    for u in 0..b.units.len() {
        if u != mover && b.units[u].hex.is_some() && !b.is_destroyed(u) {
            exclude.insert(xy(b, u).unwrap());
        }
    }
    let (options, _notes) = move_options::reduced_options(b, mover, &exclude, standup_mp, entry_edge);
    let prepared: Vec<Opt> = move_options::prepare_options(b, mover, &options);
    if prepared.is_empty() {
        return (None, "no reachable spot".into());
    }
    let set = settings(b);
    let key = |o: &Opt| (o.label.clone(), o.facing, o.mode, o.fc, o.mp_spent);
    let mut scores: HashMap<(Label, i64, &'static str, i64, i64), Score> = prepared.iter().map(|o| (key(o), Score::default())).collect();
    // the estimate: every weapon counted (MakaMek sums them; no heat limit, no firing plan)
    let saved = b.fire_ctl.replace(crate::princess_fire::FireControl::sum_all());
    b.log.quiet += 1;
    for &foe in &foes {
        let f = &b.units[foe];
        let (flabel, ffacing, ffc, fmode, fmp) = (f.hex.clone().unwrap(), f.facing.clone(), f.move_fc, f.move_mode.clone(), f.mp_spent);
        let foe_xy = xy(b, foe).unwrap();
        let mut ev = MoveEvaluator::new(b, mover, foe);
        ev.mover_physical = false;
        ev.defender_physical = false;
        let cands = ev.evaluate(b, &flabel, &ffacing, ffc, &fmode, fmp, &prepared, false);
        let by_key: HashMap<(Label, &'static str, &'static str, i64), &crate::move_eval::Candidate> = cands.iter().map(|c| (c.key4(), c)).collect();
        // the spots of one hex follow each other: its arcs to the enemy are worked out once, not again for each facing (speed, 2026-12-22)
        let mut seen_from: Option<((i64, i64), [i64; 6])> = None;
        for o in &prepared {
            let s = scores.get_mut(&key(o)).unwrap();
            let here = o.hex_xy();
            let arcs = match seen_from {
                Some((hex, arcs)) if hex == here => arcs,
                _ => arcs::arcs_between(here, foe_xy),
            };
            seen_from = Some((here, arcs));
            // an enemy in this spot's rear arc, seen or not (MakaMek counts every enemy)
            if arcs[o.facing as usize] == REAR {
                s.rear += 1;
            }
            if let Some(c) = by_key.get(&(o.label.clone(), o.facing_compass, o.mode, o.fc)) {
                s.offensive += c.dealt * arc_bonus(c.side_on_defender, set.flank_bonus);
                s.defensive += c.received * arc_bonus(c.side_on_mover, set.flank_bonus);
            }
        }
    }
    b.log.quiet -= 1;
    b.fire_ctl = saved;
    let a = set.aggressiveness;
    let mode_rank = |m: &str| match m {
        "Walk" => 1,
        "Run" => 2,
        "Jump" => 3,
        _ => 0,
    };
    let mut best: Option<(&Opt, f64, &Score)> = None;
    for o in &prepared {
        let s = &scores[&key(o)];
        let combined = a * s.offensive - (1.0 - a) * s.defensive;
        let better = match &best {
            None => true,
            Some((bo, bc, bs)) => {
                if set.rear_arc_first && s.rear != bs.rear {
                    s.rear < bs.rear
                } else if combined != *bc {
                    combined > *bc
                } else if o.fc != bo.fc {
                    o.fc > bo.fc
                } else {
                    mode_rank(o.mode) < mode_rank(bo.mode)
                }
            }
        };
        if better {
            best = Some((o, combined, s));
        }
    }
    let (o, combined, s) = best.unwrap();
    let note = format!(
        "Duke: score {} = {} x offensive {} - {} x defensive {}; {} enem{} in the rear arc [{} spots]",
        Fx(combined, 2),
        Fx(a, 2),
        Fx(s.offensive, 2),
        Fx(1.0 - a, 2),
        Fx(s.defensive, 2),
        s.rear,
        if s.rear == 1 { "y" } else { "ies" },
        prepared.len()
    );
    (Some(o.pick()), note)
}

// ---- whom to shoot and with what ---------------------------------------------------------------------------------------------------
/// One weapon that could fire from here: (id, chance to hit, expected damage of a hit, heat).
#[derive(Clone, Debug)]
struct Shot {
    id: ItemId,
    p: f64,
    damage: f64,
    heat: i64,
}

/// The weapons the attacker could fire at `target` as it stands (torso as set): in range, in arc, with a line of sight, able to hit.
fn shots_at(b: &mut Battle, u: UnitId, target: UnitId, unavailable: &crate::fasthash::HashSet<ItemId>) -> Vec<Shot> {
    let listed: Vec<ItemId> = get_weapons(&b.units[u]).into_iter().filter(|w| !unavailable.contains(w)).collect();
    let mut weapons = Vec::new();
    for w in listed {
        if !crate::tag::is_tag(b, u, w) && !crate::weapon_rules::is_ams(b, u, w) {
            weapons.push(w);
        }
    }
    let Some((tns, _, _)) = weapon_attack_tns(b, u, target, &weapons, false) else { return vec![] };
    let mut out = Vec::new();
    for (id, tn) in tns {
        let p = if tn <= 12 { crate::combat::hit_probability(tn) } else { 0.0 };
        if p <= 0.0 {
            continue;
        }
        let Some(damage) = total_damage(b, u, id) else { continue };
        let heat = b.units[u].items[id].heat.unwrap_or(0);
        out.push(Shot { id, p, damage, heat });
    }
    out
}

/// MakaMek's `Weapon.Damage` (`WeaponDefinition.TotalDamage`): a weapon's whole damage when every shot of it hits, a missile rack's
/// every missile (an LRM 20 counts 20; no cluster table). None for a weapon with no known damage.
pub fn total_damage(b: &mut Battle, u: UnitId, w: ItemId) -> Option<f64> {
    let (dps, rack) = (b.units[u].items[w].damage_per_shot?, b.units[u].items[w].rack_size);
    let missiles = if crate::weapon_rules::is_cluster(b, u, w) { rack.unwrap_or(1).max(1) } else { 1 };
    Some((dps * missiles) as f64)
}

/// The side of `target` that `attacker`'s fire would hit (Core p.73).
fn side_hit(b: &Battle, attacker: UnitId, target: UnitId) -> &'static str {
    let (Some(a), Some(t)) = (xy(b, attacker), xy(b, target)) else { return "front" };
    if a == t {
        return "front";
    }
    let facing = hex_geometry::compass_to_facing(&b.units[target].facing).unwrap_or(0);
    crate::attack_resolution::attack_side(b, a, t, facing, crate::attack_resolution::los_height(&b.units[attacker]), crate::attack_resolution::los_height(&b.units[target]))
}

/// A configuration's score (`OffensiveValueEvaluator.GetConfigurationScore` x the arc bonus).
fn config_score(shots: &[Shot], bonus: f64) -> f64 {
    shots.iter().map(|s| s.p * s.damage).sum::<f64>() * bonus
}

/// Runs `f` with the attacker's torso set to `action` (put back after).
fn with_action<T>(b: &mut Battle, u: UnitId, action: &ArcAction, f: impl FnOnce(&mut Battle) -> T) -> T {
    let saved = b.units[u].arc_action.replace(action.clone());
    b.log.quiet += 1;
    let r = f(b);
    b.log.quiet -= 1;
    b.units[u].arc_action = saved;
    r
}

/// The target: the enemy whose best torso action scores most (`WeaponsEngine`); None when no weapon could hit any.
pub fn choose_target(b: &mut Battle, attacker: UnitId) -> Option<UnitId> {
    b.units[attacker].hex.as_ref()?; // not on the map
    let unavailable = crate::ammo::unavailable_weapons(&b.units[attacker]);
    let actions = arcs::arc_options(&b.units[attacker], "ranged");
    let mut best: Option<(f64, UnitId)> = None;
    for e in enemies_on_map(b, attacker) {
        let bonus = arc_bonus(side_hit(b, attacker, e), settings(b).flank_bonus);
        for a in &actions {
            let score = with_action(b, attacker, a, |b| config_score(&shots_at(b, attacker, e, &unavailable), bonus));
            if score > 0.0 && best.is_none_or(|(s, _)| score > s) {
                best = Some((score, e));
            }
        }
    }
    best.map(|x| x.1)
}

/// The shots left for a weapon (None: no ammunition needed).
fn shots_left(b: &Battle, u: UnitId, w: ItemId) -> Option<f64> {
    let m = &b.units[u];
    let it = &m.items[w];
    if it.one_shot.unwrap_or(false) {
        return Some(if it.fired_once.unwrap_or(false) { 0.0 } else { 1.0 });
    }
    if !it.needs_ammo.unwrap_or(false) {
        return None;
    }
    let bins = crate::ammo::bins_for(m, w);
    if bins.iter().any(|x| m.items[*x].shots_left.is_none()) {
        return Some(f64::INFINITY);
    }
    Some(bins.iter().map(|x| m.items[*x].shots_left.unwrap_or(0)).sum::<i64>() as f64)
}

/// `WeaponSelectionEvaluator.SelectWeapons`: by chance to hit, then damage (highest first); a weapon that would put the projected heat
/// less dissipation over 5 is skipped; an ammunition weapon fires only at a chance of 3 / (shots left + 3) or better.
fn select(b: &mut Battle, u: UnitId, shots: &[Shot]) -> Vec<Shot> {
    let set = settings(b);
    let projected = b.units[u].current_heat + b.units[u].movement_heat + crate::heat::other_heat(b, u);
    let dissipation = compute_heat_dissipation(&b.units[u]);
    let mut sorted: Vec<Shot> = shots.to_vec();
    sorted.sort_by(|x, y| y.p.partial_cmp(&x.p).unwrap().then(y.damage.partial_cmp(&x.damage).unwrap()));
    let mut chosen = Vec::new();
    let mut heat = 0;
    for s in sorted {
        if projected + heat + s.heat - dissipation > set.heat_limit {
            continue;
        }
        if let Some(left) = shots_left(b, u, s.id) {
            if left <= 0.0 || s.p < (set.ammo_thrift / (left + set.ammo_thrift)).clamp(0.0, 1.0) {
                continue;
            }
        }
        heat += s.heat;
        chosen.push(s);
    }
    chosen
}

/// The declaration against `target`: the torso action with the best score, then the heat- and ammo-aware weapons.
pub fn choose_declaration(b: &mut Battle, ctx: &DeclCtx, attacker: UnitId, target: UnitId) -> DeclChoice {
    let mut best: Option<(f64, Vec<Shot>, ArcKey, ArcAction)> = None;
    for (key, action) in &ctx.arc_choices {
        let shots = with_action(b, attacker, action, |b| shots_at(b, attacker, target, &ctx.unavailable));
        let score = config_score(&shots, 1.0);
        if best.as_ref().is_none_or(|(s, ..)| score > *s) {
            best = Some((score, shots, key.clone(), action.clone()));
        }
    }
    let (_, shots, key, action) = best.expect("an arc choice");
    let fire = select(b, attacker, &shots);
    DeclChoice {
        weapons: fire.iter().map(|s| s.id).collect(),
        exp_dmg: fire.iter().map(|s| s.p * s.damage).sum(),
        weapon_heat: fire.iter().map(|s| s.heat).sum(),
        key_torso_arc: key.torso_arc,
        action,
        phys_names: vec![],
        phys_value: 0.0,
        held: Default::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arc_bonus_is_makameks() {
        assert_eq!(arc_bonus("rear", true), 2.0);
        assert_eq!(arc_bonus("left", true), 1.5);
        assert_eq!(arc_bonus("right", true), 1.5);
        assert_eq!(arc_bonus("front", true), 1.0);
        assert_eq!(arc_bonus("rear", false), 1.0, "the flank bonus switched off");
    }

    #[test]
    fn the_ammo_rule_needs_a_better_chance_as_the_shots_run_out() {
        // 3 / (shots + 3): 1 shot needs 75%, 3 need 50%, 27 need 10%
        let need = |left: f64| AMMO_CONSERVATION / (left + AMMO_CONSERVATION);
        assert!((need(1.0) - 0.75).abs() < 1e-12);
        assert!((need(3.0) - 0.5).abs() < 1e-12);
        assert!((need(27.0) - 0.1).abs() < 1e-12);
    }
}
