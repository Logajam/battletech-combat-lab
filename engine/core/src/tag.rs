// Translated from INTEGRATION__tag.py (session 22): TAG designation before the Ranged Attack Phase (Core p.200).
use crate::attack_resolution::single_attack_tn;
use crate::battle::{Battle, UnitId};
use crate::damage_resolution::get_weapons;
use crate::fire_modes::bin_kinds;
use crate::mech_state::ArcAction;
use crate::mech_state::all_crew_unconscious;
use crate::weapon_profiles::is_arrow;
use crate::weapon_rules::canonical_name;

pub fn is_tag(b: &mut Battle, u: UnitId, w: usize) -> bool {
    is_tag_name(&canonical_name(b, u, w))
}

/// Does an item (its normalised name: upper case, no spaces) work as a TAG? A TAG or Light TAG; and a C3 MASTER of either kind, plain or Boosted,
/// which "duplicates the function of TAG" (Core p.199, p.200; the owner, 2026-12-09: "C3 masters of any variety include the same functionality of a
/// TAG allowing them to spot or TAG targets"). Not a Slave, not a C3i computer (p.199: no TAG capability), not the Emergency Master (TO:AUE:
/// "cannot function as a TAG unit"). The master carries the range brackets of a TAG (5 / 9 / 15).
/// A Recon Camera (TO:AUE p.150) is handled as a TAG that only spots: same to-hit rules and ranges, spots for LRM indirect fire, designates nothing.
pub fn is_tag_name(n: &str) -> bool {
    n.ends_with("TAG") || n.contains("RECONCAMERA") || (n.contains("C3") && n.contains("MASTER") && !n.contains("EMERGENCY") && !n.contains("C3I") && !n.contains("SLAVE"))
}

pub fn tags(b: &mut Battle, u: UnitId) -> Vec<usize> {
    get_weapons(&b.units[u]).into_iter().filter(|w| is_tag(b, u, *w)).collect()
}

/// The 'Mech can use its own designation: a launcher with homing rounds.
pub fn uses_designation(b: &mut Battle, u: UnitId) -> bool {
    for w in get_weapons(&b.units[u]) {
        if is_arrow(b, u, w) && bin_kinds(&b.units[u], w).contains(&("homing".to_string(), String::new())) {
            return true;
        }
    }
    false
}

/// WHEN A BARE HEX IS WORTH A TAG (the owner, 2026-12-07: "artillery of any type would require TAG to go through its phase; a hex with mines in it if there
/// are LRM-15s or 20s on your team, any flavor; any hex if Thunder ammo is available somewhere on your team; any form of artillery cannons"): returns
/// (any hex will do, a mined hex will do). A TAG hit spots the hex for indirect fire (p.70) and designates it for homing rounds (p.190); a mine
/// clearing shot (p.268 of the Battlefield Support rules: a Type M attack worth 15+ damage, declared at the hex) is fired at a hex like any other.
pub fn hex_use(b: &mut Battle, team: &Option<String>) -> (bool, bool) {
    let (mut any, mut mines) = (false, false);
    for f in 0..b.units.len() {
        if &b.units[f].team != team || b.units[f].hex.is_none() || b.is_destroyed(f) {
            continue;
        }
        for w in get_weapons(&b.units[f]) {
            if is_arrow(b, f, w) || crate::weapon_profiles::is_art_cannon(b, f, w) || bin_kinds(&b.units[f], w).iter().any(|(k, _)| k == "thunder") {
                any = true;
            }
            if canonical_name(b, f, w).contains("LRM") && b.units[f].items[w].rack_size.unwrap_or(0) >= 15 {
                mines = true;
            }
        }
    }
    (any, mines)
}

/// A bare hex a unit could designate with TAG, and the number it needs.
#[derive(Clone, Debug)]
pub struct TagHex {
    pub hex: String,
    pub tn: i64,
    pub weapon: usize,
}

/// The empty hexes `attacker` could TAG now (see `hex_use`): in line of sight and in its forward arc, in range of a working TAG, with no unit
/// standing in them (a unit's hex is the unit's own "hex" aim). A mined hex counts only through the LRM-15/20 rule.
/// KEEPER K1 (INTEGRATION__KEEPERS.md): built twice already (2026-12-07); `tests/keepers.rs` fails if a person can no longer TAG an empty hex.
pub fn hex_targets(b: &mut Battle, attacker: UnitId) -> Vec<TagHex> {
    if !can_designate(b, attacker) {
        return Vec::new();
    }
    let team = b.units[attacker].team.clone();
    let (any, mines) = hex_use(b, &team);
    if !any && !mines {
        return Vec::new();
    }
    let live = tags(b, attacker);
    let mut labels: Vec<String> = b.board.map_hexes().map(|(l, _)| l.clone()).collect();
    labels.sort();
    let mut out = Vec::new();
    for hex in labels {
        let mined = b.minefields.iter().any(|m| m.hex == hex);
        if !(any || mined) || b.units.iter().any(|u| u.hex.as_deref() == Some(hex.as_str())) || !crate::hex_attack::in_forward_arc(b, attacker, &hex) {
            continue;
        }
        let Ok(mut ctx) = crate::hex_attack::prepare(b, attacker, &hex, true) else { continue };
        // the hex attack step leaves TAG out (it has its own step): the TAG's number is asked for all the same
        let silent = if ctx.own_cover { crate::attack_resolution::leg_weapons(&b.units[attacker]) } else { Default::default() };
        for &w in live.iter().filter(|w| !silent.contains(w)) {
            ctx.unavailable.remove(&w);
        }
        if ctx.indirect {
            continue;
        }
        let round = crate::hex_attack::HexRound { munition: "standard".into(), kind: String::new(), plan: crate::fire_modes::ShotPlan::with_kind("") };
        let best = live.iter().filter_map(|&w| crate::hex_attack::weapon_tn(b, &ctx, w, &round).ok().map(|tn| (tn, w))).min();
        if let Some((tn, weapon)) = best {
            out.push(TagHex { hex, tn, weapon });
        }
    }
    out
}

/// A person's TAG at a bare hex: the roll, and on a hit the hex is spotted and designated for this turn (one target a turn: a hit here replaces the
/// attacker's other TAG spot, p.200).
pub fn designate_hex(b: &mut Battle, attacker: UnitId, hex: &str) {
    let Some(h) = hex_targets(b, attacker).into_iter().find(|h| h.hex == hex) else { return };
    let a_name = b.units[attacker].side_name.clone().unwrap_or_default();
    let roll = b.roll_2d6();
    note_use(b, attacker, h.weapon);
    let wn = b.units[attacker].items[h.weapon].name.clone();
    b.log(format!("  [TAG] {}'s {} -> hex {}: needs {}, rolled {} -> {}", a_name, wn, hex, h.tn, roll, if roll >= h.tn { "DESIGNATED for this turn (p.200)" } else { "miss" }));
    if roll >= h.tn {
        b.spots.retain(|s| s.spotter != attacker);
        b.hex_spots.retain(|s| s.spotter != attacker);
        b.hex_spots.push(crate::spotting::HexSpot { spotter: attacker, hex: hex.to_string(), fires: true, tag: true });
        b.ev("SPOT").unit(attacker).sub("tag_hex").what(hex).emit(b);
    }
    b.ev("TAG_DESIGNATE").unit(attacker).sub("ground").what(&wn).tn(h.tn).roll(roll).ok(roll >= h.tn).emit(b);
}

/// An enemy a unit could designate with TAG and the to-hit number for the 'Mech and for its hex (None: not possible).
#[derive(Clone, Debug)]
pub struct TagCandidate {
    pub target: UnitId,
    pub tn_mech: Option<i64>,
    pub tn_hex: Option<i64>,
}

/// Can this unit designate at all this turn (it has a working TAG and is able to act)?
fn can_designate(b: &mut Battle, attacker: UnitId) -> bool {
    !(tags(b, attacker).is_empty()
        || b.is_destroyed(attacker)
        || b.units[attacker].shutdown
        || all_crew_unconscious(&b.units[attacker])
        || b.units[attacker].charging.is_some()
        || b.units[attacker].dfa.is_some())
}

/// The number to designate the unit itself. Infantry cannot be designated (TW p.142): only the hex it stands in.
fn at_unit(b: &mut Battle, attacker: UnitId, target: UnitId, live: &[usize]) -> Option<(i64, usize, String)> {
    if b.units[target].infantry().is_some() { None } else { single_attack_tn(b, attacker, target, live, false) }
}

/// Infantry that has used its TAG makes no leg or swarm attack this turn (TW p.220; `anti_mech::number`).
fn note_use(b: &mut Battle, attacker: UnitId, weapon: usize) {
    if b.units[attacker].infantry().is_some() {
        b.units[attacker].weapons_fired_this_turn.get_or_insert_with(Default::default).insert(weapon);
    }
}

/// The enemies `attacker` could TAG now, with their to-hit numbers (for a person's choice).
pub fn candidates(b: &mut Battle, attacker: UnitId) -> Vec<TagCandidate> {
    if !can_designate(b, attacker) || b.units[attacker].hex.is_none() {
        return Vec::new();
    }
    let live = tags(b, attacker);
    let mut out = Vec::new();
    for t in crate::forces::enemies_of(b, attacker) {
        if b.is_destroyed(t) || b.units[t].hex.is_none() {
            continue;
        }
        let m = at_unit(b, attacker, t, &live).map(|x| x.0);
        let h = single_attack_tn(b, attacker, t, &live, true).map(|x| x.0);
        if m.is_some() || h.is_some() {
            out.push(TagCandidate { target: t, tn_mech: m, tn_hex: h });
        }
    }
    out
}

/// TWIST OR FLIP BEFORE TAG (Core p.53; backlog P34, the owner 2026-12-12): "immediately prior to firing TAG" a 'Mech may torso-twist or flip its
/// arms (pp.61-62); it then cannot do either again that turn, so the twist / flip stands for its fire and physical attacks. One stance the unit
/// could take for its TAG, with the enemies and the bare hexes it could designate standing that way.
#[derive(Clone, Debug)]
pub struct TagStance {
    pub action: ArcAction,
    pub cands: Vec<TagCandidate>,
    pub hexes: Vec<TagHex>,
}

/// The twists and the arm flip `attacker` may declare just before its TAG, each with what it could designate then (the unit as it stands is
/// `candidates` / `hex_targets`, not listed here). Empty when it cannot designate, has already declared a twist or flip this turn (p.61: one a
/// turn), or can do neither (a quad, a prone 'Mech: p.62). Read only: the unit's arcs are put back as they were. Asked for a PERSON's unit only
/// (human_bots.rs, play_session.rs); the bots designate as they stand, as before.
pub fn twist_stances(b: &mut Battle, attacker: UnitId) -> Vec<TagStance> {
    if !can_designate(b, attacker) || b.units[attacker].arc_action_locked.unwrap_or(false) {
        return Vec::new();
    }
    let m = &b.units[attacker];
    let turret = crate::arcs::current_action(m).turret;
    let mut acts: Vec<ArcAction> = crate::arcs::twist_offsets(m).into_iter().filter(|t| *t != 0).map(|t| ArcAction { twist: t, flip: false, turret: turret.clone() }).collect();
    if !m.prone && crate::arcs::can_flip_arms(m) {
        acts.push(ArcAction { twist: 0, flip: true, turret: turret.clone() });
    }
    let saved = (m.arc_action.clone(), m.torso_twist, m.arms_flipped);
    let mut out = Vec::new();
    for action in acts {
        let u = &mut b.units[attacker];
        u.arc_action = Some(action.clone());
        u.torso_twist = Some(action.twist);
        u.arms_flipped = Some(action.flip);
        let cands = candidates(b, attacker);
        let hexes = hex_targets(b, attacker);
        out.push(TagStance { action, cands, hexes });
    }
    let u = &mut b.units[attacker];
    (u.arc_action, u.torso_twist, u.arms_flipped) = saved;
    out
}

/// A person's twist or arm flip just before their TAG (p.53): declared now, so it stands for the rest of the turn (arcs.rs `declare` locks it;
/// the fire and physical phases then offer only this stance) and the TAG's number is taken with it.
pub fn declare_stance(b: &mut Battle, attacker: UnitId, action: &ArcAction) {
    crate::arcs::declare(&mut b.units[attacker], action.clone());
    let a_name = b.units[attacker].side_name.clone().unwrap_or_default();
    b.log(format!("  [TAG] {} {} before firing TAG; it stands for the rest of the turn (Core p.53).", a_name, crate::arcs::describe(&b.units[attacker], action)));
}

/// The Devices step of the TAG phase, run before the TAG designations (the owner, 2026-12-10: chaff pods and mine dispensers are used in the TAG phase,
/// the pods before any TAG roll). `device` lets a person decide for their own units (None: the bot rule decides).
pub fn device_step(b: &mut Battle, order: &[UnitId], device: &mut dyn FnMut(&mut Battle, UnitId, &crate::chaff::DeviceOffer) -> Option<crate::chaff::DeviceAnswer>) {
    for &u in order {
        if let Some(o) = crate::chaff::offer(b, u) {
            match device(b, u, &o) {
                Some(ans) => crate::chaff::apply(b, u, &ans),
                None => crate::chaff::bot_use(b, u),
            }
        }
    }
    b.chaff.starts.clear();
}

/// TAG designation for any number of units, in initiative order; `target_of(unit)` is the enemy it designates. `chosen` lets a
/// person decide for their own units (None: not theirs, the stubs decide as before).
pub fn designation_units(b: &mut Battle, order: &[UnitId], target_of: &mut dyn FnMut(&mut Battle, UnitId) -> Option<UnitId>, chosen: &mut dyn FnMut(&mut Battle, UnitId, &[TagCandidate]) -> Option<Option<(UnitId, &'static str)>>) {
    for &m in order {
        b.units[m].tag_designated = None;
    }
    b.hex_spots.clear();

    // a new turn's spots start here: TAG hits below are the first (spotting.rs; p.70)
    b.spots.clear();
    // SIMULTANEOUS ATTACKS (house rule, the owner 2026-12-21: the TAG phase counts too): each side is asked for its whole list in a row
    let blocked;
    let order: &[UnitId] = if b.cfg.has("SIMULTANEOUS_ATTACKS") && b.cfg.b("SIMULTANEOUS_ATTACKS") {
        blocked = crate::attack_resolution::team_blocks(b, order);
        &blocked
    } else {
        order
    };
    for &attacker in order {
        let cands = candidates(b, attacker);
        // a bare hex is on offer too (hex_use); only a person's choice can take it, a bot's answer is None for it (gladiator_bots.rs) and goes on below
        let ground = hex_targets(b, attacker);
        // a person may also be asked when nothing is in reach as the unit stands: a twist or flip before the TAG may bring a target into its arc
        // (p.53; human_bots.rs asks only then). The bots' answer to that is None and they go on below as before.
        if !cands.is_empty() || !ground.is_empty() || can_designate(b, attacker) {
            b.tag_hex_pick = None;
            if let Some(choice) = chosen(b, attacker, &cands) {
                if let Some((target, aim)) = choice {
                    designate_with(b, attacker, target, aim);
                } else if let Some(hex) = b.tag_hex_pick.take() {
                    designate_hex(b, attacker, &hex);
                }
                continue;
            }
        }
        if let Some(target) = target_of(b, attacker) {
            designate(b, attacker, target);
        }
    }
}

fn designate(b: &mut Battle, attacker: UnitId, target: UnitId) {
    let live = tags(b, attacker);
    if live.is_empty()
        || b.is_destroyed(attacker)
        || b.is_destroyed(target)
        || b.units[attacker].shutdown
        || all_crew_unconscious(&b.units[attacker])
        || b.units[attacker].charging.is_some()
        || b.units[attacker].dfa.is_some()
    {
        return;
    }
    let a_name = b.units[attacker].side_name.clone().unwrap_or_default();
    let t_name = b.units[target].side_name.clone().unwrap_or_default();
    let useful = uses_designation(b, attacker);
    if !crate::stubs::stub_fire_tag(b, &a_name, useful) {
        return;
    }
    let at_mech = at_unit(b, attacker, target, &live);
    let at_hex = single_attack_tn(b, attacker, target, &live, true);
    if at_mech.is_none() && at_hex.is_none() {
        b.log(format!("  [TAG] {} can't designate {} (no LOS, range or arc).", a_name, t_name));
        return;
    }
    let aim = crate::stubs::stub_tag_aim(b, &a_name, at_mech.as_ref().map(|x| x.0), at_hex.as_ref().map(|x| x.0));
    roll_designation(b, attacker, target, aim, at_mech, at_hex);
}

/// A person's designation: `aim` "mech" or "hex" of `target`.
fn designate_with(b: &mut Battle, attacker: UnitId, target: UnitId, aim: &'static str) {
    let live = tags(b, attacker);
    let at_mech = at_unit(b, attacker, target, &live);
    let at_hex = single_attack_tn(b, attacker, target, &live, true);
    if (aim == "hex" && at_hex.is_none()) || (aim != "hex" && at_mech.is_none()) {
        return;
    }
    roll_designation(b, attacker, target, aim, at_mech, at_hex);
}

fn roll_designation(b: &mut Battle, attacker: UnitId, target: UnitId, aim: &'static str, at_mech: Option<(i64, usize, String)>, at_hex: Option<(i64, usize, String)>) {
    let a_name = b.units[attacker].side_name.clone().unwrap_or_default();
    let t_name = b.units[target].side_name.clone().unwrap_or_default();
    let (tn, weapon, note) = if aim == "hex" { at_hex.unwrap() } else { at_mech.unwrap() };
    note_use(b, attacker, weapon);
    let roll = b.roll_2d6();
    // the number's parts, as the ranged attack lines show theirs (bug B16, the owner 2026-11-22: "TAG's to-hit number is not expanded";
    // a known change from the answer key, whose test `stage6_battles.rs` was removed 2026-11-24); read only, after the roll
    let parts = crate::attack_resolution::weapon_attack_parts(b, attacker, target, weapon, aim == "hex").unwrap_or_default();
    let parts = crate::tn_parts::text(&parts);
    // a Recon Camera only spots: it "never designates targets for TAG-guided weapons" (TO:AUE p.150)
    let camera = b.units[attacker].items[weapon].name.to_uppercase().replace([' ', '-'], "").contains("RECONCAMERA");
    if roll >= tn && !camera && b.units[target].tag_designated.as_deref() != Some("mech") {
        b.units[target].tag_designated = Some(aim.to_string());
    }
    if roll >= tn {
        // p.70: a 'Mech that hits a target with TAG also spots it for indirect fire (no spotter-attacking modifier)
        crate::spotting::tag_spot(b, attacker, target);
    }
    let what = if aim == "hex" { format!("{}'s hex", t_name) } else { t_name };
    let wn = b.units[attacker].items[weapon].name.clone();
    b.log(format!("  [TAG] {}'s {} -> {}: needs {} ({}; {}), rolled {} -> {}", a_name, wn, what, tn, note, parts, roll, if roll >= tn { "DESIGNATED for this turn (p.200)" } else { "miss" }));
    b.ev("TAG_DESIGNATE").unit(attacker).other(target).sub(if aim == "hex" { "hex" } else { "mech" }).what(&wn).tn(tn).roll(roll).ok(roll >= tn).emit(b);
}
