// On-board artillery (session 30; the owner, 2026-11-20: "Artillery has to be on board with what the units can use"; no
// Battlefield Support strikes or Assets). Rust only: the Python answer key is frozen.
//
// THE RULES (Core Rulebook):
//   p.182 ARROW IV (and Thumper / Sniper launchers, which this project fires by the same rules: the owner, RULES_REVIEW F55):
//     fired at a hex. Close (7-17 hexes): lands in the same phase (built before, attack_resolution). Distant (18 hexes or
//     more): announced in the Ranged Attack Phase with the target hex recorded, ammunition and heat spent that turn, the
//     attacker movement and indirect modifiers of that turn kept; it lands in the NEXT turn's Ranged Attack Phase. Base
//     Target Number Gunnery + 4 (+ indirect modifiers if applicable); never modified for range, target movement or an
//     immobile target. A miss scatters: 1D6 on the Scatter Diagram (p.155) for the direction, distance = the Margin of
//     Failure for a distant shot (half of it, rounded up, for a close one); never outside the launcher's firing arc (it
//     lands in the last hex of its path inside the arc). No aimed shot, no anti-missile systems.
//   pp.182-183 AREA EFFECT: the full damage strikes every unit in the hex it lands in and the splash every unit in the
//     hexes next to it - friend or foe, in 5-point groupings (p.181 AE).
//   The maximum ranges (TO:AR, in mapsheets: Arrow IV 8 / 9) are far beyond any board here, so a distant shot has no
//   upper limit on the board.
//
// WHO FIRES A DISTANT SHOT: a bot decision. STUB_DISTANT_ARTILLERY (default "never": the bots' own artillery targeting is
// built elsewhere - Princess / CASPAR from MegaMek's ArtilleryTargetingControl, which Hydra borrows (2026-11-21); Gladiator
// has none yet, the owner 2026-11-20 "stub markers for features Gladiator and Hydra don't know how to do or use yet").
use crate::battle::{Battle, UnitId};
use crate::equipment::ItemId;
use crate::hex_geometry;
use crate::los::hex_distance;

/// Distant artillery fire starts here (p.182: 18 hexes or more).
pub const DISTANT_MIN: i64 = 18;
/// No upper limit on the board (the TO:AR maximums are 8+ mapsheets).
pub const DISTANT_REACH: i64 = 999;
/// The longest scatter path looked at when the firing arc is recorded.
const MAX_SCATTER: i64 = 40;

/// A distant shot in flight: announced on `fired_turn`, lands in the next turn's Ranged Attack Phase.
#[derive(Clone, Debug, PartialEq)]
pub struct PendingStrike {
    pub attacker: UnitId,
    pub weapon: ItemId,
    pub fired_turn: i64,
    /// the target hex, and where the launcher stood when it fired (the direction of the attack)
    pub impact: (i64, i64),
    pub from: (i64, i64),
    /// the Target Number, as announced (that turn's attacker movement and indirect modifiers included)
    pub tn: i64,
    pub damage: i64,
    pub splash: i64,
    /// how many hexes a scatter may go in each Scatter Diagram direction before it leaves the launcher's firing arc
    /// (recorded when it fired: the launcher may have moved since)
    pub arc_steps: [i64; 6],
    /// the round it carries: "standard" is the area-effect damage above; a hex munition (smoke, inferno) lands as its own effect (hex_munitions.rs). The
    /// distant rule (18+ hexes, p.182) is the launcher's: any round it carries may go the distance
    pub munition: String,
}

fn hex_xy(b: &Battle, u: UnitId) -> Option<(i64, i64)> {
    b.units[u].hex.as_deref().and_then(|h| hex_geometry::parse_hex_label(h).ok())
}

/// How far a scatter may run from `impact` in each direction and stay in `weapon`'s firing arc now.
pub fn arc_steps(b: &Battle, attacker: UnitId, weapon: ItemId, impact: (i64, i64)) -> [i64; 6] {
    let mut out = [0; 6];
    for (d, slot) in out.iter_mut().enumerate() {
        let (dx, dy) = hex_geometry::FACING_DELTAS[d];
        let mut s = 0;
        while s < MAX_SCATTER && crate::attack_resolution::in_firing_arc(b, attacker, weapon, (impact.0 + dx * (s + 1), impact.1 + dy * (s + 1))) {
            s += 1;
        }
        *slot = s;
    }
    out
}

/// A distant shot is announced (p.182): ammunition and heat are already spent by the caller; this records it.
/// The impact hex is the target's, unless Princess aimed the shot at another hex (princess_artillery.rs).
pub fn announce(b: &mut Battle, attacker: UnitId, weapon: ItemId, target: UnitId, tn: i64, damage: i64, splash: i64) {
    let aimed = crate::princess_artillery::aimed_hex(b, attacker, weapon, target);
    let Some(impact) = aimed.or_else(|| hex_xy(b, target)) else { return };
    announce_at(b, attacker, weapon, impact, tn, damage, splash, "standard");
}

/// A distant shot announced at a given hex (a person's shot at a hex, or `announce`'s resolved aim).
pub fn announce_at(b: &mut Battle, attacker: UnitId, weapon: ItemId, impact: (i64, i64), tn: i64, damage: i64, splash: i64, munition: &str) {
    let turn = b.units[attacker].turn_number;
    let impact = hex_geometry::ground(impact);
    let Some(from) = hex_xy(b, attacker) else { return };
    let arc = arc_steps(b, attacker, weapon, impact);
    let wname = b.units[attacker].items[weapon].name.clone();
    let label = hex_geometry::hex_label(impact.0, impact.1).unwrap_or_default();
    // the target hex is SECRET until the shot lands (Core p.182: the player "secretly" records it): the log every viewer reads says only that a distant shot
    // was announced; the landing line names the hex
    b.log(format!("    {} fires DISTANT (target hex secret until it lands; lands next turn, needs {} then).", wname, tn));
    let _ = (&label, from);
    b.pending_artillery.push(PendingStrike { attacker, weapon, fired_turn: turn, impact, from, tn, damage, splash, arc_steps: arc, munition: munition.to_string() });
}

/// A team's own distant shots in flight, for ITS player's map only (the owner, 2026-12-20: the markers): [{hex, by, weapon, lands}], `lands` the turn it arrives.
/// The other side, a watcher and the shared log never get this (the target hex is secret until it lands, Core p.182).
pub fn strikes_json(b: &Battle, team: &Option<String>) -> serde_json::Value {
    strikes_of(b, Some(team))
}

/// EVERY side's shots in flight, for a game nobody plays in (bots against bots, watched): the owner, 2026-12-21: a bot's target hexes are "visible to a third-party
/// observer, but not to a player facing that bot (secret information)". A game with a person in it never sends this.
pub fn strikes_all_json(b: &Battle) -> serde_json::Value {
    strikes_of(b, None)
}

fn strikes_of(b: &Battle, team: Option<&Option<String>>) -> serde_json::Value {
    let list: Vec<serde_json::Value> = b
        .pending_artillery
        .iter()
        .filter(|s| team.is_none_or(|t| &b.units[s.attacker].team == t) && !crate::weapon_profiles::is_homing_round(&s.munition))
        .filter_map(|s| {
            let hex = hex_geometry::hex_label(s.impact.0, s.impact.1).ok()?;
            Some(serde_json::json!({"hex": hex, "by": b.units[s.attacker].side_name, "weapon": b.units[s.attacker].items[s.weapon].name, "lands": s.fired_turn + 1}))
        })
        .collect();
    serde_json::Value::Array(list)
}

/// The distant shots landing in this Ranged Attack Phase: those announced on an earlier turn.
pub fn resolve_pending(b: &mut Battle, turn: i64) {
    // a homing round is not rolled here: it arrives when its firer's own fire slot is done (`resolve_homing`; the owner, 2026-12-06)
    let (due, keep): (Vec<PendingStrike>, Vec<PendingStrike>) = std::mem::take(&mut b.pending_artillery).into_iter().partition(|s| s.fired_turn < turn && !crate::weapon_profiles::is_homing_round(&s.munition));
    b.pending_artillery = keep;
    for s in due {
        let wname = b.units[s.attacker].items[s.weapon].name.clone();
        let a_name = b.units[s.attacker].side_name.clone().unwrap_or_default();
        let label = hex_geometry::hex_label(s.impact.0, s.impact.1).unwrap_or_default();
        let roll = b.roll_2d6();
        if roll >= s.tn {
            b.log(format!("  [Artillery] {}'s distant {} lands on hex {}: needs {}, rolled {} -> HIT (p.182).", a_name, wname, label, s.tn, roll));
            land_round(b, &s, s.impact);
            continue;
        }
        // p.182: a distant miss scatters its full Margin of Failure, held inside the launcher's arc as it fired
        let mof = s.tn - roll;
        let direction = b.pick_number(6) - 1;
        let steps = mof.min(s.arc_steps[direction as usize]);
        let (dx, dy) = hex_geometry::FACING_DELTAS[direction as usize];
        let land = (s.impact.0 + dx * steps, s.impact.1 + dy * steps);
        let land_label = hex_geometry::hex_label(land.0, land.1).ok();
        let on_board = land_label.as_ref().is_some_and(|l| b.board.hexes.contains_key(l));
        b.log(format!(
            "  [Artillery] {}'s distant {} at hex {}: needs {}, rolled {} -> miss by {}; scatters {} hex{} (direction {}){} to {}{}.",
            a_name,
            wname,
            label,
            s.tn,
            roll,
            mof,
            mof,
            if mof == 1 { "" } else { "es" },
            direction + 1,
            if steps < mof { format!(", held to {} by the firing arc", steps) } else { String::new() },
            land_label.clone().unwrap_or_else(|| "off the board".to_string()),
            if on_board { "" } else { " - off the board, no effect" }
        ));
        if on_board {
            land_round(b, &s, land);
        }
    }
}

/// The distant homing rounds `attacker` fired on an earlier turn arrive now, after its own fire slot (the owner, 2026-12-06: "on the turn it arrives;
/// activates even if the unit holds fire"). Each looks for the TAG-designated targets of THIS turn; a person assigns each in turn (`pick`).
/// `attacker` None: every one still waiting (the end of the phase's sweep for a firer that had no slot).
pub fn resolve_homing(b: &mut Battle, turn: i64, attacker: Option<UnitId>, pick: HomingPick) {
    let (due, keep): (Vec<PendingStrike>, Vec<PendingStrike>) =
        std::mem::take(&mut b.pending_artillery).into_iter().partition(|s| s.fired_turn < turn && crate::weapon_profiles::is_homing_round(&s.munition) && attacker.is_none_or(|a| a == s.attacker));
    b.pending_artillery = keep;
    let of = due.len();
    for (n, s) in due.into_iter().enumerate() {
        let wname = b.units[s.attacker].items[s.weapon].name.clone();
        let a_name = b.units[s.attacker].side_name.clone().unwrap_or_default();
        let label = hex_geometry::hex_label(s.impact.0, s.impact.1).unwrap_or_default();
        b.log(format!("  [Artillery] {}'s distant homing {} arrives over hex {} (p.190).", a_name, wname, label));
        homing_payload(b, s.attacker, s.weapon, s.impact, s.from, n + 1, of, &mut *pick);
    }
}

/// How far from the chosen hex a homing round looks for a TAG-designated target (p.190).
pub const HOMING_SEARCH: i64 = 8;

/// One target a homing round may be assigned to: a TAG-designated 'Mech or hex (later: other units, buildings).
#[derive(Clone, Debug)]
pub struct HomingCand {
    pub target: UnitId,
    /// "mech" or "hex" (what the TAG designated)
    pub aim: String,
    /// hexes from the hex the round was sent to
    pub distance: i64,
    /// a BARE hex a TAG designated (the owner, 2026-12-07; `target` is then the unit that TAGged it): the hex's label
    pub hex: Option<String>,
}

/// Who picks the target of one homing round: (battle, the unit that fired it, the weapon, the targets, which round this is, how many
/// rounds are being assigned in all) -> the index of the chosen target. A bot's answer is always 0, the nearest.
pub type HomingPick<'a> = &'a mut dyn FnMut(&mut Battle, UnitId, ItemId, &[HomingCand], usize, usize) -> usize;

/// The pick of a caller with nobody to ask: the nearest target.
pub fn nearest_pick(_: &mut Battle, _: UnitId, _: ItemId, _: &[HomingCand], _: usize, _: usize) -> usize {
    0
}

/// Every TAG-designated target (a friendly TAG designated it THIS turn) within 8 hexes of `impact`, nearest first (ties: roster order).
pub fn homing_candidates(b: &mut Battle, attacker: UnitId, impact: (i64, i64)) -> Vec<HomingCand> {
    let team = b.units[attacker].team.clone();
    let mut found: Vec<HomingCand> = Vec::new();
    for sp in b.spots.clone() {
        if !sp.tag || b.units[sp.spotter].team != team || b.units[sp.target].tag_designated.is_none() || b.is_destroyed(sp.target) {
            continue;
        }
        if let Some(xy) = hex_xy(b, sp.target) {
            let d = hex_distance(impact, xy);
            if d <= HOMING_SEARCH && !found.iter().any(|f| f.target == sp.target) {
                found.push(HomingCand { target: sp.target, aim: b.units[sp.target].tag_designated.clone().unwrap_or_default(), distance: d, hex: None });
            }
        }
    }
    // a bare hex a friendly TAG designated this turn (tag.rs `designate_hex`)
    for hs in b.hex_spots.clone() {
        if !hs.tag || b.units[hs.spotter].team != team || b.is_destroyed(hs.spotter) {
            continue;
        }
        if let Ok(xy) = hex_geometry::parse_hex_label(&hs.hex) {
            let d = hex_distance(impact, xy);
            if d <= HOMING_SEARCH && !found.iter().any(|f| f.hex.as_deref() == Some(hs.hex.as_str())) {
                found.push(HomingCand { target: hs.spotter, aim: "hex".to_string(), distance: d, hex: Some(hs.hex.clone()) });
            }
        }
    }
    found.sort_by_key(|c| (c.distance, c.target, c.hex.clone()));
    found
}

/// THE PAYLOAD OF A HOMING ARROW IV ROUND (Core p.190; the owner, 2026-12-06: "that entire process is the payload"). It is worked out only when the round
/// ARRIVES (the same phase for a close shot, the next turn's Ranged Attack Phase for a distant one): it looks for a target a friendly TAG designated this
/// turn, within 8 hexes of the hex it was sent to (no line of sight, the minimum range does not matter). None: the round fails, nothing happens, no
/// scatter. One: it homes on that. Several: `pick` chooses (a person is asked, `number` of `of`; a bot takes the nearest). A designated 'Mech: 2D6 with
/// no modifiers, 4+ is 20 direct-fire damage to it (its facing against the firing 'Mech) and 5 area damage to everything else in its hex; 3 or less is 5
/// area damage to everything in that hex. A designated HEX (TAG aimed at the hex): everything in it takes 5 area damage (the 20 has nothing to hurt).
pub fn homing_payload(b: &mut Battle, attacker: UnitId, weapon: ItemId, impact: (i64, i64), from: (i64, i64), number: usize, of: usize, pick: HomingPick) {
    let wname = b.units[attacker].items[weapon].name.clone();
    let cands = homing_candidates(b, attacker, impact);
    if cands.is_empty() {
        b.log(format!("    {}'s homing round finds no TAG-designated target within {} hexes of the hex: it fails (p.190).", wname, HOMING_SEARCH));
        return;
    }
    let k = if cands.len() == 1 { 0 } else { pick(b, attacker, weapon, &cands, number, of).min(cands.len() - 1) };
    let (mut t, aim) = (cands[k].target, cands[k].aim.clone());
    let (mut t_name, mut t_xy) = match &cands[k].hex {
        Some(h) => (format!("hex {}", h), hex_geometry::parse_hex_label(h).unwrap()),
        None => (b.units[t].side_name.clone().unwrap_or_default(), hex_xy(b, t).unwrap()),
    };
    if cands.len() > 1 {
        b.log(format!("    {}'s homing round is assigned to {} (of {} TAG-designated targets in reach).", wname, t_name, cands.len()));
    }
    // NEMESIS PODS (Core p.194): a friend of the firer tagged by an enemy Nemesis pod in a hex next to the intended target draws the missile on 1-3 (1D6);
    // with several such friends each is equally likely
    if aim != "hex" {
        let team = b.units[attacker].team.clone();
        let mut near: Vec<UnitId> = Vec::new();
        for u in 0..b.units.len() {
            if u != t && b.units[u].team == team && !b.is_destroyed(u) && crate::electronics::pod_hostile_to(b, "nemesis", &team, u) && hex_xy(b, u).is_some_and(|p| hex_distance(p, t_xy) == 1) {
                near.push(u);
            }
        }
        // Nemesis pods lying in hexes next to the intended target draw it too (the owner, 2026-12-12, a forum ruling: electronics.rs `HexPod`)
        let mut pod_hexes: Vec<(String, (i64, i64))> = Vec::new();
        for p in crate::electronics::hex_pods_hostile_to(b, &team) {
            if let Ok(xy) = hex_geometry::parse_hex_label(&p.hex) {
                if hex_distance(xy, t_xy) == 1 && !pod_hexes.iter().any(|q| q.0 == p.hex) {
                    pod_hexes.push((p.hex.clone(), xy));
                }
            }
        }
        if !near.is_empty() || !pod_hexes.is_empty() {
            let die = b.pick_number(6);
            if die <= 3 {
                let k = near.len() + pod_hexes.len();
                let pick = (b.pick_number(k as i64) - 1) as usize;
                if pick >= near.len() {
                    let (h, xy) = pod_hexes[pick - near.len()].clone();
                    b.log(format!("    {}'s homing round: a Nemesis pod lying in hex {} next to {} draws it (1D6 {}, 1-3; p.194): {} area-effect damage to everything in that hex.", wname, h, t_name, die, crate::weapon_profiles::HOMING_AE));
                    area_strike(b, attacker, from, xy, crate::weapon_profiles::HOMING_AE, 0, None);
                    return;
                }
                let n = near[pick];
                let nn = b.units[n].side_name.clone().unwrap_or_default();
                b.log(format!("    {}'s homing round: a Nemesis pod on {} next to {} draws it (1D6 {}, 1-3; p.194).", wname, nn, t_name, die));
                t = n;
                t_name = nn;
                t_xy = hex_xy(b, n).unwrap();
            } else {
                if near.is_empty() {
                    b.log(format!("    {}'s homing round: a Nemesis pod lies next to {} but the round keeps its target (1D6 {}; p.194).", wname, t_name, die));
                } else {
                    b.log(format!("    {}'s homing round: a Nemesis-tagged friend stands next to {} but the round keeps its target (1D6 {}; p.194).", wname, t_name, die));
                }
            }
        }
    }
    let dmg = crate::weapon_profiles::homing_damage(b, attacker, weapon);
    let ae = crate::weapon_profiles::HOMING_AE;
    if aim == "hex" {
        b.log(format!("    {}'s homing round homes on the TAG-designated hex of {}: {} area-effect damage to everything in it (p.190).", wname, t_name, ae));
        area_strike(b, attacker, from, t_xy, ae, 0, None);
        return;
    }
    let roll = b.roll_2d6();
    let need = crate::weapon_profiles::HOMING_TN;
    if roll >= need {
        let facing = hex_geometry::compass_to_facing(&b.units[t].facing).unwrap();
        let side = crate::attack_resolution::attack_side_on(b, t, from, t_xy, facing, crate::attack_resolution::standing(), crate::attack_resolution::standing());
        b.log(format!("    {}'s homing round homes on {}: needs {}, rolled {} -> HIT: {} direct-fire damage, {} area-effect damage to the rest of the hex (p.190).", wname, t_name, need, roll, dmg, ae));
        b.ev("HOMING_HIT").unit(attacker).other(t).sub("mech").what(&wname).dmg(dmg as f64).emit(b);
        crate::attack_resolution::resolve_hit(b, t, dmg, crate::mech_state::DamageType::Ballistic, side, "", false, crate::attack_resolution::Cover::No, false);
        area_strike(b, attacker, from, t_xy, ae, 0, Some(t));
    } else {
        b.log(format!("    {}'s homing round homes on {}: needs {}, rolled {} -> miss: {} area-effect damage to everything in its hex (p.190).", wname, t_name, need, roll, ae));
        b.buildings.burst_on = Some(t);
        area_strike(b, attacker, from, t_xy, ae, 0, None);
        b.buildings.burst_on = None;
    }
}

/// A distant shot's round comes down on `at`: its hex effect (smoke, inferno) or the area-effect damage of a standard round.
fn land_round(b: &mut Battle, s: &PendingStrike, at: (i64, i64)) {
    if s.munition == "standard" || !crate::hex_munitions::land(b, s.attacker, s.weapon, &s.munition, at) {
        b.blast_aim(s.impact);
        wide_blast(b, s.attacker, s.weapon);
        area_strike(b, s.attacker, s.from, at, s.damage, s.splash, None);
    }
}

/// The piece whose shell comes down next reaches farther than the hexes beside its own (`area_strike` takes the rings).
pub fn wide_blast(b: &mut Battle, by: UnitId, w: ItemId) {
    b.blast_far = crate::weapon_profiles::artillery_kind(b, by, w).map_or(&[], crate::weapon_profiles::far_rings);
}

// ---- WHOM A BLAST REACHES (Core p.181, type AE) --------------------------------------------------------------------------
// One answer for every area weapon (artillery, bombs, booby traps, airburst mortars, Apollo saturation) and for what the bots expect of one. The cause of
// the old fault (blasts ignored height and depth, 2027-01-01) was that each of them kept its own list of "everyone this near" and none asked how high
// anyone stood. Core's wording takes in every unit, so this is one rule for all kinds (the owner, 2026-12-22: Core's shared rules for every unit).

/// The level a burst on `impact` goes off at: the ground or the water's surface, or the roof of a building there.
pub fn burst_level(board: &crate::board_parser::Board, impact: (i64, i64), on_roof: bool) -> i64 {
    let Some(info) = board.info_xy(impact.0, impact.1) else { return 0 };
    if info.bld.is_some() && !on_roof {
        return info.ground_level.unwrap_or(info.level);
    }
    info.surface_level.unwrap_or(info.level)
}

/// Does a burst on `impact` at level `base` reach a unit of height `h` at `xy`, and is that unit in partial cover from it? None: it is spared.
///   * It reaches the level it goes off at and the one above, units in the air by the level they fly at.
///   * Someone who stands lower is hit only if their line-of-sight level comes up to it. Nobody wholly under water is ever hit.
///   * Two hexes out and more the damage comes from the struck hex, from a source two levels tall: out of its sight, no damage; partial cover counts.
pub fn blast_reaches(board: &crate::board_parser::Board, impact: (i64, i64), base: i64, xy: (i64, i64), h: crate::los::Height) -> Option<crate::attack_resolution::Cover> {
    use crate::attack_resolution::Cover;
    use crate::los::{Height, Rides};
    let info = board.info_xy(xy.0, xy.1)?;
    if h.submerged(info) {
        return None;
    }
    // (inside a building: its floors are shared out by `hybrid_buildings::blast_share`; here its ground counts)
    let level = if let Rides::Floor(_) = h.rides { info.surface_level.unwrap_or(info.level) } else { h.rides.base(info) };
    if level > base + 1 || level < base && level + h.levels < base {
        return None;
    }
    if hex_distance(hex_geometry::ground(impact), hex_geometry::ground(xy)) >= 2 {
        let source = Height { levels: 2, standing: true, superheavy: false, rides: Rides::Air(base) };
        let line = crate::los::trace_los_path(impact, xy, board, source, h).ok()?;
        if !line.result.los {
            return None;
        }
        if line.steps.last().is_some_and(|s| s.partial_cover > 0) {
            return Some(Cover::Partial);
        }
    }
    Some(Cover::No)
}

/// `blast_reaches` for unit `u` where it stands now.
pub fn blast_hits(b: &Battle, impact: (i64, i64), base: i64, u: UnitId) -> Option<crate::attack_resolution::Cover> {
    blast_reaches(&b.board, impact, base, hex_xy(b, u)?, b.units[u].height())
}

/// The part of the hexes round `xy` from which a burst would still reach a unit of height `h` there: what a near miss is worth to a bot.
pub fn splash_share(board: &crate::board_parser::Board, xy: (i64, i64), h: crate::los::Height) -> f64 {
    let (x, y) = hex_geometry::ground(xy);
    let round: Vec<(i64, i64)> = hex_geometry::FACING_DELTAS.iter().map(|d| (x + d.0, y + d.1)).filter(|n| board.info_xy(n.0, n.1).is_some()).collect();
    if round.is_empty() {
        return 1.0;
    }
    round.iter().filter(|n| blast_reaches(board, **n, burst_level(board, **n, false), xy, h).is_some()).count() as f64 / round.len() as f64
}

/// Area-effect damage landing on `impact` (pp.182-183): `damage` to every unit standing in the hex, `splash` to every unit
/// in the six hexes next to it, friend or foe, roster order, as far as the blast reaches them (`blast_reaches`, p.181). The hit-location side is taken from `from` (the launcher)
/// for the impact hex and from the impact hex for its ring. `skip`: a unit the caller has already dealt with.
pub fn area_strike(b: &mut Battle, by: UnitId, from: (i64, i64), impact: (i64, i64), damage: i64, splash: i64, skip: Option<UnitId>) {
    // CORE_BUILDINGS (p.136): aimed at someone on a roof it bursts up there, on the building and everyone on the roof; aimed at a hex, or at
    // someone inside, it bursts at ground level, on the building and everyone in it but nobody on the roof. The hexes next to it the same way.
    let on_roof = b.board.interiors && skip.or(b.buildings.burst_on).is_some_and(|t| b.units[t].hex.as_deref().is_some_and(|h| !hex_geometry::is_inside_label(h) && crate::buildings::at(&b.board, h).is_some()));
    // HYBRID_BUILDINGS: the floor it bursts on inside, the aimed unit's own
    let floor = skip.or(b.buildings.burst_on).map_or(0, |t| b.units[t].floor);
    let impact = hex_geometry::ground(impact);
    let base = burst_level(&b.board, impact, on_roof);
    let far = std::mem::take(&mut b.blast_far);
    let out_to = |d: i64| -> i64 { if d >= 2 { far.get(d as usize - 2).copied().unwrap_or(0) } else { 0 } };
    if b.board.interiors && !far.is_empty() {
        let mut labels: Vec<String> = b.board.hexes.keys().filter(|l| hex_geometry::parse_hex_label(l).is_ok_and(|x| out_to(hex_distance(impact, x)) > 0)).cloned().collect();
        labels.sort();
        for l in labels {
            let hit = out_to(hex_distance(impact, hex_geometry::parse_hex_label(&l).unwrap()));
            crate::buildings::strike(b, by, &l, hit);
        }
    }
    if b.board.interiors {
        for (i, l) in crate::hex_munitions::hex_and_ring(b, impact).into_iter().enumerate() {
            let hit = if i == 0 && hex_geometry::parse_hex_label(&l) == Ok(impact) { damage } else { splash };
            if hit > 0 {
                crate::buildings::strike(b, by, &l, hit);
            }
        }
    }
    // an artillery strike clears minefields in the struck hex (p.156)
    if let Ok(label) = hex_geometry::hex_label(impact.0, impact.1) {
        crate::hex_munitions::clear_by_blast(b, &label);
        // the explosion graphic (play page): every landing is announced; `other` names the unit the shell was aimed at when the caller
        // dealt with it (`skip`): the page showed that blast when the attack arrow arrived (from the ATTACK event), so it skips these
        let aim = b.log.ev.aim.take().filter(|a| *a != label);
        let mut ev = b.ev("BLAST").sub("big").what(&label).n(if splash > 0 { 1 } else { 0 }).aim(aim);
        if let Some(t) = skip {
            ev = ev.other(t);
        }
        ev.emit(b);
    }
    for u in 0..b.units.len() {
        if Some(u) == skip || b.is_destroyed(u) || crate::carriers::aboard(b, u) {
            continue; // (not its passengers: their carrier takes it, TW p.228)
        }
        let Some(xy) = hex_xy(b, u) else { continue };
        let d = hex_distance(impact, xy);
        let (mut amount, origin, where_) = match d {
            0 => (damage, from, "in the impact hex"),
            1 => (splash, impact, "next to the impact"),
            _ if out_to(d) > 0 => (out_to(d), impact, "in the blast"),
            _ => continue,
        };
        if amount <= 0 || origin == xy {
            continue;
        }
        let name = b.units[u].side_name.clone().unwrap_or_default();
        let Some(cover) = blast_hits(b, impact, base, u) else {
            b.log(format!("      {} is {}, but the blast does not reach it there (height, depth or a hill between; p.181).", name, where_));
            continue;
        };
        if b.board.interiors {
            let h = b.units[u].hex.clone().unwrap_or_default();
            let (within, stands) = (hex_geometry::is_inside_label(&h), crate::buildings::at(&b.board, &h).is_some());
            if stands && within == on_roof {
                continue;
            }
            if within && b.units[u].indoors {
                amount = crate::hybrid_buildings::blast_share(b, u, if d == 0 { floor } else { 0 }, amount);
                if amount == 0 {
                    continue;
                }
            }
        }
        let facing = hex_geometry::compass_to_facing(&b.units[u].facing).unwrap();
        let side = crate::attack_resolution::attack_side_on(b, u, origin, xy, facing, crate::attack_resolution::standing(), crate::attack_resolution::standing());
        b.log(format!("      {} is {}: {} area-effect damage.", name, where_, amount));
        crate::attack_resolution::resolve_area(b, u, amount, side, cover);
    }
}
