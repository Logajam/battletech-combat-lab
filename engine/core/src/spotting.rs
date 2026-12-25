// Spotting and indirect fire (session 30; the owner, 2026-11-20: "Lets start with functionality that princess probably
// needs. Split fire, indirect fire, and artillery."). Rust only: the Python answer key is frozen.
//
// THE RULES (Core Rulebook):
//   p.70 INDIRECT FIRE: some weapons (LRM and Thunderbolt launchers...) may attack a target the attacker has no line of
//     sight to; an attacker WITH line of sight may not fire indirectly at that target. A friendly 'Mech with line of sight
//     to the target is the spotter. Modifiers, on top of the standard ones: +1 indirect fire; +1 if the spotter also
//     attacks this phase (and +1 to the spotter's own attacks); terrain counted along the spotter's line, not the firer's;
//     plus the spotter's attacker movement modifier. No aimed shots, no Artemis bonus; partial cover is ignored unless
//     it comes from a building or water: a target standing in Depth 1 water keeps its +1 and its leg protection
//     (`attack_resolution::indirect_cover`, code review 2026-12-11, A4); building cover is not built (no building partial cover). Narc: Narc-equipped missiles may fire indirectly at a Narc-pod
//     target with no spotter, and leave out the spotter's modifiers (indirect +1 and the target hex's terrain stay; no direct Narc
//     bonus): `attack_resolution::prepare_declaration`, `Battle::narc_indirect` (code review 2026-12-11, G-A2). TAG: a 'Mech that TAGs a target spots it
//     and ignores the spotter-attacking modifier; it may not spot a different target that turn.
//   p.203 COCKPIT COMMAND CONSOLE: the secondary MechWarrior can spot without incurring any of the Spotter Attacking
//     modifiers (`console_spots_free`; added 2026-11-20 with Princess's spotting, N2).
//   p.62 SPOTTING: the spotter is declared with the indirect attack; it may not have declared a charge or a death from
//     above; it spots one target a turn; any number of 'Mechs may fire indirectly at that target.
//   pp.182-183: Arrow IV (and Thumper / Sniper, the owner's wiring, RULES_REVIEW F55) adds the indirect modifiers "if
//     applicable"; artillery cannons may be fired indirectly. TO:AUE p.136: 'Mech mortars may fire indirectly with no
//     spotter (+2 more); with a spotter they follow the standard rules.
//
// HOW IT RUNS HERE. Attacks in this engine are rolled as each unit declares, so the spotters are settled FIRST, at the
// start of the Ranged Attack Phase (`declare_spotting`, in initiative order): each unit that will spot names its target
// and whether it also fires (the +1 then applies to its own attacks and to the indirect attacks it spots for). A TAG hit
// earlier in the turn is a spot of the TAG's target with no attacking penalty. The firer, when it has no line of sight,
// takes the friendly spotter of that target that gives it the lowest modifier (`best_spotter`; the rules let the firer
// choose, and the lowest is simply the best legal pick). Who spots is a bot decision: STUB_SPOT for every bot until
// the MegaMek bots get their own rule (TASK_SPECS / PROJECT_MAP backlog B); Hydra plans its team's spots by price
// (`hydra::choose_spot`, 2026-11-21); Gladiator keeps the stub (the owner: "Be sure to have stub markers for features
// Gladiator and Hydra don't know how to do or use yet").
use crate::battle::{Battle, UnitId};
use crate::equipment::ItemId;
use crate::hex_geometry::parse_hex_label;
use crate::los::hex_distance;
use crate::mech_state::all_crew_unconscious;

pub const INDIRECT_MODIFIER: i64 = 1;
pub const SPOTTER_ATTACKING_MODIFIER: i64 = 1;

/// One spot this turn: `spotter` spots `target`; `fires`: it also attacks this phase; `tag`: the spot is a TAG hit
/// (no spotter-attacking modifier, p.70).
#[derive(Clone, Debug, PartialEq)]
pub struct Spot {
    pub spotter: UnitId,
    pub target: UnitId,
    pub fires: bool,
    pub tag: bool,
}

/// A spot of a HEX this turn (a person's; hex_attack.rs): `spotter` has line of sight to `hex`, and friends may fire indirectly at that hex
/// through it (p.70, "a target": a hex is one, p.56). One target a turn, unit or hex (p.62).
#[derive(Clone, Debug, PartialEq)]
pub struct HexSpot {
    pub spotter: UnitId,
    pub hex: String,
    pub fires: bool,
    /// a TAG hit on a bare hex (tag.rs `designate_hex`; the owner, 2026-12-07): spots the hex with no Spotter Attacking modifier and
    /// designates it for homing rounds (p.190). Kept when the turn's spotting is declared, like a unit's TAG spot.
    pub tag: bool,
}

/// The spotter an indirect attack uses and what it adds to the Target Number.
#[derive(Clone, Debug)]
pub struct SpotterUse {
    pub spotter: UnitId,
    /// terrain along the spotter's line of sight (replaces the firer's LOS modifier)
    pub los_modifier: i64,
    /// +1 indirect, + the spotter's movement modifier, + 1 if it also attacks (not for a TAG spot)
    pub extra: i64,
    pub note: String,
}

/// Can this weapon fire indirectly (with a spotter)? LRM launchers of every kind but the Streak LRM (it needs a lock),
/// MML (its LRM rounds), Thunderbolt, 'Mech mortars, Arrow IV / Thumper / Sniper, artillery cannons.
pub fn can_fire_indirect(b: &mut Battle, u: UnitId, w: ItemId) -> bool {
    let n = crate::weapon_rules::canonical_name(b, u, w);
    (n.contains("LRM") && !n.contains("STREAK"))
        || n.contains("MML")
        || n.contains("THUNDERBOLT")
        || crate::advanced_weapons::is_mortar(b, u, w)
        || crate::weapon_profiles::is_arrow(b, u, w)
        || crate::weapon_profiles::is_art_cannon(b, u, w)
}

/// The unit's weapons that can fire indirectly.
pub fn indirect_capable(b: &mut Battle, u: UnitId) -> Vec<ItemId> {
    crate::damage_resolution::get_weapons(&b.units[u]).into_iter().filter(|w| can_fire_indirect(b, u, *w)).collect()
}

fn hex_of(b: &Battle, u: UnitId) -> Option<(i64, i64)> {
    b.units[u].hex.as_deref().and_then(|h| parse_hex_label(h).ok())
}

/// Line of sight from `from` to `to` now: (has LOS, terrain modifier along it).
pub fn sight(b: &Battle, from: UnitId, to: UnitId) -> Option<(bool, i64)> {
    let (a, t) = (hex_of(b, from)?, hex_of(b, to)?);
    let h = (crate::attack_resolution::los_height(&b.units[from]), crate::attack_resolution::los_height(&b.units[to]));
    let trace = crate::los::trace_los_path(a, t, &b.board, h.0, h.1).ok()?;
    // the spotter's line modifiers leave partial cover out (p.70: indirect fire ignores partial cover; the target's water cover, which it
    // keeps, is added by the attack itself: `attack_resolution::indirect_cover`; code review 2026-12-11, A4)
    let cover = trace.steps.last().map_or(0, |s| s.partial_cover);
    Some((trace.result.los, trace.result.modifier - cover))
}

/// May this unit spot at all this turn (p.62: not after declaring a charge or a death from above)?
pub fn can_spot(b: &mut Battle, u: UnitId) -> bool {
    let m = &b.units[u];
    if m.hex.is_none() || m.shutdown || all_crew_unconscious(m) || m.charging.is_some() || m.dfa.is_some() || crate::electronics::haywire_on(m) {
        return false;
    }
    !b.is_destroyed(u)
}

/// The spot `u` declared this turn, if any.
pub fn spot_of(b: &Battle, u: UnitId) -> Option<&Spot> {
    b.spots.iter().find(|s| s.spotter == u)
}

/// The hex `u` spots this turn, if any.
pub fn hex_spot_of(b: &Battle, u: UnitId) -> Option<&HexSpot> {
    b.hex_spots.iter().find(|s| s.spotter == u)
}

/// Does `u` spot (a unit or a hex) and hold its own fire this turn?
pub fn holds_fire_to_spot(b: &Battle, u: UnitId) -> bool {
    spot_of(b, u).is_some_and(|s| !s.fires) || hex_spot_of(b, u).is_some_and(|s| !s.fires)
}

/// Line of sight from `from` to a hex as the target (p.58): (has LOS, terrain modifier along it, the hex's own terrain left out).
pub fn hex_sight(b: &Battle, from: UnitId, hex: &str) -> Option<(bool, i64)> {
    let (a, t) = (hex_of(b, from)?, parse_hex_label(hex).ok()?);
    if a == t {
        return Some((true, 0));
    }
    let trace = crate::los::trace_los_to_hex(a, t, &b.board, crate::attack_resolution::los_height(&b.units[from])).ok()?;
    Some((trace.result.los, trace.result.modifier))
}

/// The best friendly spotter of `hex` for `attacker`'s indirect attack on it (lowest added modifier; ties: roster order).
pub fn best_hex_spotter(b: &mut Battle, attacker: UnitId, hex: &str) -> Option<SpotterUse> {
    let team = b.units[attacker].team.clone();
    let spots: Vec<HexSpot> = b.hex_spots.iter().filter(|s| s.hex == hex && s.spotter != attacker).cloned().collect();
    let mut best: Option<SpotterUse> = None;
    for s in spots {
        if b.units[s.spotter].team != team || !can_spot(b, s.spotter) {
            continue;
        }
        let Some((true, los_modifier)) = hex_sight(b, s.spotter, hex) else { continue };
        let amm = crate::combat::amm_of(&b.units[s.spotter], &b.units[s.spotter].move_mode);
        let attacking = if s.fires && !s.tag && !console_spots_free(b, s.spotter) { SPOTTER_ATTACKING_MODIFIER } else { 0 };
        let extra = INDIRECT_MODIFIER + amm + attacking;
        if best.as_ref().is_none_or(|x| los_modifier + extra < x.los_modifier + x.extra) {
            let name = b.units[s.spotter].side_name.clone().unwrap_or_default();
            let note = format!("indirect +{}, spotter {} AMM +{}{}, terrain from the spotter +{}", INDIRECT_MODIFIER, name, amm, if attacking > 0 { ", spotter also attacks +1" } else { "" }, los_modifier);
            best = Some(SpotterUse { spotter: s.spotter, los_modifier, extra, note });
        }
    }
    // A UNIT hit by TAG this turn (p.70) spots the hex it stands in (the owner, 2026-12-06: "the hex was designated by TAG, an enemy 'Mech stands in it", and an
    // Arrow IV was refused with "no friendly unit spots it"). The TAG spot carries no spotter-attacking modifier. A unit spotted the ordinary way does NOT
    // make its hex a spotted hex (the owner, 2026-12-20: "Standard arrow IV is being allowed to fire indirectly without the hex being spotted. (The unit
    // in the hex is spotted. Not the same thing.)"): the hex must be spotted itself, with the hex spot (`hex_spots`, the Hex page's "Spot this hex").
    let here: Vec<Spot> = b.spots.iter().filter(|s| s.tag && s.spotter != attacker && b.units[s.target].hex.as_deref() == Some(hex)).cloned().collect();
    for s in here {
        if b.units[s.spotter].team != team || !can_spot(b, s.spotter) {
            continue;
        }
        let Some((true, los_modifier)) = sight(b, s.spotter, s.target) else { continue };
        let amm = crate::combat::amm_of(&b.units[s.spotter], &b.units[s.spotter].move_mode);
        let attacking = if attacking_penalty(b, &s) { SPOTTER_ATTACKING_MODIFIER } else { 0 };
        let extra = INDIRECT_MODIFIER + amm + attacking;
        if best.as_ref().is_none_or(|x| los_modifier + extra < x.los_modifier + x.extra) {
            let name = b.units[s.spotter].side_name.clone().unwrap_or_default();
            let note = format!("indirect +{}, {} {} AMM +{}{}, terrain from the spotter +{}", INDIRECT_MODIFIER, if s.tag { "TAG by" } else { "spotter" }, name, amm, if attacking > 0 { ", spotter also attacks +1" } else { "" }, los_modifier);
            best = Some(SpotterUse { spotter: s.spotter, los_modifier, extra, note });
        }
    }
    best
}

/// A working Cockpit Command Console's second warrior spots, so the Spotter Attacking modifiers do not apply (p.203).
pub fn console_spots_free(b: &Battle, u: UnitId) -> bool {
    crate::mech_state::console_active(&b.units[u])
}

/// Does this spot carry the Spotter Attacking modifiers (p.70: the spotter also attacks; not for TAG, not with a console)?
fn attacking_penalty(b: &Battle, s: &Spot) -> bool {
    s.fires && !s.tag && !console_spots_free(b, s.spotter)
}

/// The +1 a spotter's OWN attacks take this phase (p.70), with the note for the log.
pub fn own_attack_modifier(b: &Battle, u: UnitId) -> i64 {
    match spot_of(b, u) {
        Some(s) if attacking_penalty(b, s) => SPOTTER_ATTACKING_MODIFIER,
        // a hex spot carries the same +1 (p.70)
        _ if hex_spot_of(b, u).is_some_and(|s| s.fires && !s.tag && !console_spots_free(b, u)) => SPOTTER_ATTACKING_MODIFIER,
        _ => 0,
    }
}

/// The best friendly spotter for `attacker`'s indirect attack on `target` (lowest added modifier; ties: roster order).
pub fn best_spotter(b: &mut Battle, attacker: UnitId, target: UnitId) -> Option<SpotterUse> {
    let team = b.units[attacker].team.clone();
    let spots: Vec<Spot> = b.spots.iter().filter(|s| s.target == target && s.spotter != attacker).cloned().collect();
    let mut best: Option<SpotterUse> = None;
    for s in spots {
        if b.units[s.spotter].team != team || !can_spot(b, s.spotter) {
            continue;
        }
        let Some((true, los_modifier)) = sight(b, s.spotter, target) else { continue };
        let amm = crate::combat::amm_of(&b.units[s.spotter], &b.units[s.spotter].move_mode);
        let attacking = if attacking_penalty(b, &s) { SPOTTER_ATTACKING_MODIFIER } else { 0 };
        let extra = INDIRECT_MODIFIER + amm + attacking;
        if best.as_ref().is_none_or(|x| los_modifier + extra < x.los_modifier + x.extra) {
            let name = b.units[s.spotter].side_name.clone().unwrap_or_default();
            let note = format!(
                "indirect +{}, spotter {}{} AMM +{} [{}]{}, terrain from the spotter +{}",
                INDIRECT_MODIFIER,
                name,
                if s.tag { " (TAG)" } else { "" },
                amm,
                b.units[s.spotter].move_mode,
                if attacking > 0 { format!(", spotter also attacks +{}", attacking) } else { String::new() },
                los_modifier
            );
            best = Some(SpotterUse { spotter: s.spotter, los_modifier, extra, note });
        }
    }
    best
}

/// The Ranged Attack Phase's first step: who spots what this turn. TAG hits (made before the phase) are spots already;
/// every other unit, in `order`, may declare one: its bot's `choose_spot` (Princess / CASPAR: `princess_spot`, MegaMek's
/// rule; Hydra: `hydra::choose_spot`, its team plan; Gladiator: STUB_SPOT).
pub fn declare_spotting(b: &mut Battle, order: &[UnitId], bot: &mut dyn crate::attack_resolution::RangedBot) {
    let tagged: Vec<Spot> = b.spots.iter().filter(|s| s.tag).cloned().collect();
    b.spots = tagged;
    b.hex_spots.retain(|s| s.tag);
    for &u in order {
        if spot_of(b, u).is_some() || hex_spot_of(b, u).is_some() || !can_spot(b, u) {
            continue;
        }
        let choice = match bot.choose_spot_aim(b, u) {
            Some((crate::split_fire::Aim::Hex(hex), fires)) => {
                // a person spots a hex (hex_attack.rs): it must see it (p.62)
                let a_name = b.units[u].side_name.clone().unwrap_or_default();
                if hex_sight(b, u, &hex).is_some_and(|x| x.0) {
                    b.log(format!("  [Spot] {} spots hex {} for indirect fire (p.70){}.", a_name, hex, if fires { "; it also fires (+1 to its own attacks and to the indirect fire it spots for)" } else { " and holds its own fire" }));
                    b.hex_spots.push(HexSpot { spotter: u, hex, fires, tag: false });
                } else {
                    b.log(format!("  [Spot] {} cannot see hex {} - no spot.", a_name, hex));
                }
                None
            }
            Some((crate::split_fire::Aim::Unit(t), fires)) => Some((t, fires)),
            None => None,
        };
        if let Some((target, fires)) = choice {
            let (a_name, t_name) = (b.units[u].side_name.clone().unwrap_or_default(), b.units[target].side_name.clone().unwrap_or_default());
            b.log(format!(
                "  [Spot] {} spots {} for indirect fire (p.70){}.",
                a_name,
                t_name,
                if !fires {
                    " and holds its own fire".to_string()
                } else if console_spots_free(b, u) {
                    "; it also fires (its command console's warrior spots: no Spotter Attacking modifier, p.203)".to_string()
                } else {
                    format!("; it also fires (+{} to its own attacks and to the indirect fire it spots for)", SPOTTER_ATTACKING_MODIFIER)
                }
            ));
            b.spots.push(Spot { spotter: u, target, fires, tag: false });
            b.ev("SPOT").unit(u).other(target).sub("declared").emit(b);
        }
    }
}

/// A TAG hit spots its target for indirect fire (p.70), with no spotter-attacking modifier.
pub fn tag_spot(b: &mut Battle, designator: UnitId, target: UnitId) {
    b.spots.retain(|s| s.spotter != designator);
    b.spots.push(Spot { spotter: designator, target, fires: true, tag: true });
    b.ev("SPOT").unit(designator).other(target).sub("tag").emit(b);
}

/// Can weapon `w` of unit `f` reach a target `d` hexes away by indirect fire through a spotter? Its range brackets; an
/// artillery weapon (Arrow IV / Thumper / Sniper, artillery cannons) has none in the equipment table, and reaches with a
/// spotter, at any distance: the close shot (7-17) and the distant one (18+, p.182) both need a spotter when there is no line of sight (the owner, 2026-12-03). Before 2026-11-21
/// artillery never counted here, so no unit spotted for an Arrow IV carrier.
pub fn reaches_indirectly(b: &mut Battle, f: UnitId, w: ItemId, d: i64) -> bool {
    if crate::weapon_profiles::is_arrow(b, f, w) || crate::weapon_profiles::is_art_cannon(b, f, w) {
        return d >= 1; // a spotter serves the close shot and the distant one alike (the owner, 2026-12-03)
    }
    crate::weapon_selection::range_bracket(b, f, w, d).is_some()
}

/// The enemies `u` could usefully spot now: ones it sees that a friend can't see but could hit indirectly (an
/// indirect-capable weapon within its long range), with how many such friends. For the spotting stub.
pub fn spot_candidates(b: &mut Battle, u: UnitId) -> Vec<(UnitId, usize, i64)> {
    let team = b.units[u].team.clone();
    let friends: Vec<UnitId> = (0..b.units.len()).filter(|&f| f != u && b.units[f].team == team && b.units[f].hex.is_some()).collect();
    let mut out = Vec::new();
    for e in crate::forces::enemies_of(b, u) {
        if b.units[e].hex.is_none() {
            continue;
        }
        let Some((true, _)) = sight(b, u, e) else { continue };
        let mut helped = 0;
        for &f in &friends {
            if b.is_destroyed(f) || b.units[f].shutdown {
                continue;
            }
            if !matches!(sight(b, f, e), Some((false, _))) {
                continue;
            }
            let d = match (hex_of(b, f), hex_of(b, e)) {
                (Some(x), Some(y)) => hex_distance(x, y),
                _ => continue,
            };
            let ws = indirect_capable(b, f);
            if ws.iter().any(|&w| reaches_indirectly(b, f, w, d)) {
                helped += 1;
            }
        }
        if helped > 0 {
            let d = match (hex_of(b, u), hex_of(b, e)) {
                (Some(x), Some(y)) => hex_distance(x, y),
                _ => continue,
            };
            out.push((e, helped, d));
        }
    }
    out
}

/// PRINCESS / CASPAR SPOTTING (backlog N2, the owner 2026-11-20: "Princess needs its artillery code"; MegaMek
/// `FireControl.getSpotAction` and `Princess` fire-phase handling, MegaMek main 3f9f2fd). `plan_damage`: the expected damage
/// of the unit's own firing plan this phase (None: no target / no plan). MegaMek's rule:
///   * a unit firing for useful damage (>= `MIN_USEFUL_FIRING_DAMAGE`, 1.0) does not spot unless it has a working command
///     console (whose second warrior spots without the attacking penalty, p.203); with one it spots AND fires;
///   * otherwise it spots the CLOSEST enemy it can see (a tie: one of them at random, MegaMek `Compute.randomInt`, drawn
///     from the battle's dice as T16's random draws are) and holds its trivial fire (MegaMek `spotInsteadOfTrivialFire`;
///     its exception for a shot that switches TSM on is not ported: the engine's TSM runs on heat, not on a shot);
///   * a unit with no firing plan spots only if it is not unjamming instead (MegaMek: the unjam plan comes first).
/// MegaMek spots whether or not any friend can fire indirectly at the target; so does this. Its other disqualifiers:
/// already spotting (the caller skips such a unit), `canSpot` (`can_spot`; sprinting / evading are not in the engine), a
/// Haywire iNarc pod (built 2026-12-10: `can_spot`).
pub const MIN_USEFUL_FIRING_DAMAGE: f64 = 1.0;

pub fn princess_spot(b: &mut Battle, u: UnitId, plan_damage: Option<f64>) -> Option<(UnitId, bool)> {
    let useful = plan_damage.is_some_and(|d| d >= MIN_USEFUL_FIRING_DAMAGE);
    if useful && !console_spots_free(b, u) {
        return None;
    }
    if plan_damage.is_none() && !b.units[u].unjamming.is_empty() {
        return None;
    }
    let me = hex_of(b, u)?;
    let mut closest: Vec<UnitId> = Vec::new();
    let mut shortest = i64::MAX;
    for e in crate::forces::enemies_of(b, u) {
        if b.units[e].hex.is_none() || b.is_destroyed(e) {
            continue;
        }
        let Some((true, _)) = sight(b, u, e) else { continue };
        let Some(t) = hex_of(b, e) else { continue };
        let d = hex_distance(me, t);
        if d < shortest {
            shortest = d;
            closest.clear();
            closest.push(e);
        } else if d == shortest {
            closest.push(e);
        }
    }
    if closest.is_empty() {
        return None;
    }
    let target = if closest.len() > 1 { closest[b.pick_number(closest.len() as i64) as usize - 1] } else { closest[0] };
    Some((target, useful))
}

// ===== THE PERSON'S SPOTTING ACTION (the owner, 2026-12-03) =====
// the owner: "Spotting is a special action. Its the player's job to assign spotters before the Indirect fire units are assigned
// targets." So a person is not asked a spotting question at the start of the phase (`declare_spotting` skips their units): while
// one of their units is asked for its target, the page may make ANY of their units that has not fired yet this phase a spotter
// (the `spot` query, play_session.rs; `set_person_spot`), and only when a friend could use the spot (the owner: "if there are units
// on your team that could benefit from spotting, only then do TAG and Spotting become options"; `spot_users`).
// Core p.70 adds the Spotter Attacking +1 when the spotter ALSO attacks in the phase. The engine rolls each unit's attacks as it
// declares, so the spot carries the person's word for it (`fires`): a spotter that holds fire is held to it when its turn comes
// (`holds_fire_to_spot`); one whose turn is over without firing spots with `fires` false; one that has fired cannot spot any more,
// because its attacks were rolled without the +1 that spotting puts on them (p.70).

use crate::split_fire::Aim;

/// Has `u` fired any weapon in this Ranged Attack Phase?
pub fn has_fired(b: &Battle, u: UnitId) -> bool {
    crate::split_fire::state_of(b, u).is_some_and(|s| !s.used.is_empty())
}

fn aim_hex(b: &Battle, aim: &Aim) -> Option<(i64, i64)> {
    match aim {
        Aim::Unit(t) => hex_of(b, *t),
        Aim::Hex(h) => parse_hex_label(h).ok(),
    }
}

/// Line of sight from `from` to a target that is a unit or a hex: (has LOS, terrain modifier along it).
fn aim_sight(b: &Battle, from: UnitId, aim: &Aim) -> Option<(bool, i64)> {
    match aim {
        Aim::Unit(t) => sight(b, from, *t),
        Aim::Hex(h) => hex_sight(b, from, h),
    }
}

/// The friends that could fire indirectly at `aim` through `spotter` now: its team, not the spotter, still to fire this phase,
/// with a weapon that can fire indirectly and reaches it; one that sees the target only with a 'Mech mortar (p.70: an attacker that
/// sees the target may not fire indirectly at it; TO:AUE p.136: a mortar may).
pub fn spot_users(b: &mut Battle, spotter: UnitId, aim: &Aim) -> Vec<UnitId> {
    let team = b.units[spotter].team.clone();
    let Some(t) = aim_hex(b, aim) else { return Vec::new() };
    let mut out = Vec::new();
    for f in 0..b.units.len() {
        if f == spotter || b.units[f].team != team || b.units[f].hex.is_none() || b.is_destroyed(f) || b.units[f].shutdown || b.ranged_acted.contains(&f) {
            continue;
        }
        // a friend that sees the target may not fire indirectly at it (p.70), except with a 'Mech mortar (TO:AUE p.136; the owner, 2026-12-03)
        let sees = match aim_sight(b, f, aim) {
            Some((false, _)) => false,
            Some((true, _)) => true,
            None => continue,
        };
        let Some(fh) = hex_of(b, f) else { continue };
        let d = hex_distance(fh, t);
        let ws = if sees { crate::advanced_weapons::indirect_weapons(b, f) } else { indirect_capable(b, f) };
        if ws.iter().any(|&w| reaches_indirectly(b, f, w, d)) {
            out.push(f);
        }
    }
    out
}

/// What `spotter` spotting `aim` adds to a friend's indirect attack (p.70): (terrain along the spotter's line, the spotter's
/// attacker movement modifier, the Spotter Attacking +1 when it also fires), or why it cannot spot it. The +1 indirect fire
/// modifier comes on top. A TAG spot of the same target carries no Spotter Attacking modifier.
pub fn spot_terms(b: &mut Battle, spotter: UnitId, aim: &Aim, fires: bool) -> Result<(i64, i64, i64), String> {
    if !can_spot(b, spotter) {
        return Err("it cannot spot now (shut down, out of the fight, or it declared a charge or a death from above)".into());
    }
    let tag = spot_of(b, spotter).filter(|s| s.tag).map(|s| s.target);
    if let Some(t) = tag {
        if *aim != Aim::Unit(t) {
            return Err("it hit with TAG this turn, so that target is its spot".into());
        }
    }
    if let Aim::Unit(t) = aim {
        if b.units[*t].team == b.units[spotter].team || b.units[*t].hex.is_none() || b.is_destroyed(*t) {
            return Err("only an enemy on the map (or a hex) can be spotted".into());
        }
    }
    let Some((true, los)) = aim_sight(b, spotter, aim) else { return Err("it has no line of sight to that target".into()) };
    let amm = crate::combat::amm_of(&b.units[spotter], &b.units[spotter].move_mode);
    let attacking = if fires && tag.is_none() && !console_spots_free(b, spotter) { SPOTTER_ATTACKING_MODIFIER } else { 0 };
    Ok((los, amm, attacking))
}

/// The words for what a spot adds, e.g. "+3: indirect +1, Scout walked +1, light woods on its line +1".
fn terms_text(b: &Battle, spotter: UnitId, (los, amm, attacking): (i64, i64, i64)) -> String {
    let mut parts = vec![format!("indirect +{}", INDIRECT_MODIFIER), format!("spotter's movement ({}) +{}", b.units[spotter].move_mode, amm)];
    if los != 0 {
        parts.push(format!("terrain on the spotter's line +{}", los));
    }
    if attacking != 0 {
        parts.push(format!("spotter also fires +{}", attacking));
    }
    format!("+{}: {}", INDIRECT_MODIFIER + los + amm + attacking, parts.join(", "))
}

fn aim_json(b: &Battle, aim: &Aim) -> (serde_json::Value, String) {
    match aim {
        Aim::Unit(t) => (serde_json::json!(t), b.units[*t].side_name.clone().unwrap_or_default()),
        Aim::Hex(h) => (serde_json::json!(format!("hex:{}", h)), format!("hex {}", h)),
    }
}

/// This turn's spots of `team`, each with what it adds to an indirect attack (for the page's markers).
pub fn spots_json(b: &mut Battle, team: &str) -> serde_json::Value {
    let mut all: Vec<(UnitId, Aim, bool, bool)> = b.spots.iter().map(|s| (s.spotter, Aim::Unit(s.target), s.fires, s.tag)).collect();
    all.extend(b.hex_spots.iter().map(|s| (s.spotter, Aim::Hex(s.hex.clone()), s.fires, s.tag)));
    let mut out = Vec::new();
    for (u, aim, fires, tag) in all {
        if b.units[u].team.as_deref() != Some(team) {
            continue;
        }
        let (target, target_name) = aim_json(b, &aim);
        let terms = spot_terms(b, u, &aim, fires && !tag).ok();
        out.push(serde_json::json!({"spotter": u, "name": b.units[u].side_name.clone().unwrap_or_default(), "target": target, "target_name": target_name,
            "fires": fires, "tag": tag, "adds": terms.map(|t| INDIRECT_MODIFIER + t.0 + t.1 + t.2), "why": terms.map(|t| terms_text(b, u, t))}));
    }
    serde_json::json!(out)
}

/// The units of `team` that could spot `aim` now, and for whom: the page's "Spot with..." list.
pub fn spotters_json(b: &mut Battle, team: &str, aim: &Aim) -> serde_json::Value {
    let mut out = Vec::new();
    for u in 0..b.units.len() {
        if b.units[u].team.as_deref() != Some(team) || b.units[u].hex.is_none() || b.is_destroyed(u) || has_fired(b, u) || crate::carriers::attached(b, u) {
            continue;
        }
        let acted = b.ranged_acted.contains(&u);
        let Ok(fire) = spot_terms(b, u, aim, !acted) else { continue };
        let users = spot_users(b, u, aim);
        if users.is_empty() {
            continue;
        }
        let hold = spot_terms(b, u, aim, false).unwrap_or(fire);
        let current = spot_of(b, u).is_some_and(|s| Aim::Unit(s.target) == *aim) || hex_spot_of(b, u).is_some_and(|s| Aim::Hex(s.hex.clone()) == *aim);
        let names: Vec<String> = users.iter().map(|&f| b.units[f].side_name.clone().unwrap_or_default()).collect();
        out.push(serde_json::json!({"unit": u, "name": b.units[u].side_name.clone().unwrap_or_default(), "acted": acted, "current": current,
            "adds_fire": INDIRECT_MODIFIER + fire.0 + fire.1 + fire.2, "adds_hold": INDIRECT_MODIFIER + hold.0 + hold.1 + hold.2,
            "why": terms_text(b, u, fire), "users": names}));
    }
    serde_json::json!(out)
}

/// A person's spotting action: `spotter` spots `aim` (None: stops spotting), and says whether it also fires this phase.
pub fn set_person_spot(b: &mut Battle, spotter: UnitId, aim: Option<Aim>, fires: bool) -> Result<(), String> {
    let name = b.units[spotter].side_name.clone().unwrap_or_default();
    if has_fired(b, spotter) {
        return Err(format!("{} has fired this phase: spot before firing", name));
    }
    let Some(aim) = aim else {
        let had = b.spots.iter().any(|s| s.spotter == spotter && !s.tag) || b.hex_spots.iter().any(|s| s.spotter == spotter && !s.tag);
        b.spots.retain(|s| s.spotter != spotter || s.tag);
        b.hex_spots.retain(|s| s.spotter != spotter || s.tag);
        if had {
            b.log(format!("  [Spot] {} stops spotting.", name));
        }
        return Ok(());
    };
    if spot_of(b, spotter).is_some_and(|s| s.tag && Aim::Unit(s.target) == aim) {
        return Err(format!("{} already spots that target with its TAG hit", name));
    }
    // a unit whose turn is over without firing does not attack this phase
    let fires = fires && !b.ranged_acted.contains(&spotter);
    spot_terms(b, spotter, &aim, fires)?;
    if spot_users(b, spotter, &aim).is_empty() {
        return Err("no friend could fire at that target indirectly through this spotter".into());
    }
    b.spots.retain(|s| s.spotter != spotter);
    b.hex_spots.retain(|s| s.spotter != spotter);
    let (_, t_name) = aim_json(b, &aim);
    b.log(format!(
        "  [Spot] {} spots {} for indirect fire (p.70){}.",
        name,
        t_name,
        if !fires {
            " and holds its own fire".to_string()
        } else if console_spots_free(b, spotter) {
            "; it also fires (its command console's warrior spots: no Spotter Attacking modifier, p.203)".to_string()
        } else {
            format!("; it also fires (+{} to its own attacks and to the indirect fire it spots for)", SPOTTER_ATTACKING_MODIFIER)
        }
    ));
    match aim {
        Aim::Unit(t) => {
            b.spots.push(Spot { spotter, target: t, fires, tag: false });
            b.ev("SPOT").unit(spotter).other(t).sub("declared").emit(b);
        }
        Aim::Hex(hex) => b.hex_spots.push(HexSpot { spotter, hex, fires, tag: false }),
    }
    Ok(())
}

/// Could a TAG hit by `designator` help its team (the owner, 2026-12-03: TAG is offered only then)? A friend's semi-guided LRMs
/// (p.193) or homing Arrow IV rounds (p.183), the designator's own included, or another friend's weapon that can fire
/// indirectly through the spot a TAG hit makes (p.70).
pub fn tag_helps_team(b: &mut Battle, designator: UnitId) -> bool {
    let team = b.units[designator].team.clone();
    for f in 0..b.units.len() {
        if b.units[f].team != team || b.units[f].hex.is_none() || b.is_destroyed(f) {
            continue;
        }
        for w in crate::damage_resolution::get_weapons(&b.units[f]) {
            if crate::fire_modes::bin_kinds(&b.units[f], w).iter().any(|(k, _)| k == "semiguided" || k == "homing") {
                return true;
            }
        }
        if f != designator && !indirect_capable(b, f).is_empty() {
            return true;
        }
    }
    false
}
