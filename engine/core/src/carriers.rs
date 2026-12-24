//! Infantry aboard other units (Total Warfare pp.223-228): inside a vehicle's troop space, or as mechanized battle armor on the handholds of an
//! OmniMech, an OmniVehicle or, with magnetic clamps, of any ground unit.
//! While aboard, the infantry stands in its carrier's hex, takes no turn, makes no attack and is no target (`attached`). The carrier's own move is where
//! it gets on and off: at the end of it, one unit off a turn.
use crate::anti_mech::{infantry_hit, wipe};
use crate::battle::{Battle, UnitId};
use crate::mech_state::DamageType;
use crate::equipment::ItemId;
use crate::hex_share::Class;
use crate::infantry::{self, suit_alive};
use crate::mech_state::{compute_walk_mp, is_immobile, Mech};
use crate::unit_kind::Motive;

/// Where a passenger is: its carrier, and whether it hangs on the outside (mechanized battle armor).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aboard {
    pub carrier: UnitId,
    pub outside: bool,
}

/// A place a waiting unit could take at the end of the carrier's move.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Berth {
    pub unit: UnitId,
    pub outside: bool,
}

pub fn of(m: &Mech) -> Option<Aboard> {
    m.infantry().and_then(|d| d.aboard).or_else(|| m.proto().and_then(|d| d.aboard).map(|(carrier, _)| Aboard { carrier, outside: true }))
}

pub fn aboard(b: &Battle, u: UnitId) -> bool {
    of(&b.units[u]).is_some()
}

/// Is it on another unit, as a passenger or as a swarm: it has no hex of its own and nobody can shoot at it?
pub fn attached(b: &Battle, u: UnitId) -> bool {
    let m = &b.units[u];
    of(m).is_some() || m.infantry().is_some_and(|d| d.swarming.is_some())
}

/// Everyone aboard `carrier` who still lives.
pub fn load(b: &Battle, carrier: UnitId) -> Vec<UnitId> {
    (0..b.units.len()).filter(|&u| of(&b.units[u]).is_some_and(|a| a.carrier == carrier) && !b.units[u].destroyed).collect()
}

/// The battle armor on the outside of `carrier`: one unit, or two on a large vehicle (TW p.226; TO:AUE p.190).
pub fn riders(b: &Battle, carrier: UnitId) -> Vec<UnitId> {
    if b.units[carrier].ridden.is_none() {
        return Vec::new();
    }
    load(b, carrier).into_iter().filter(|&u| of(&b.units[u]).is_some_and(|a| a.outside)).collect()
}

/// What the unit takes of a troop space, in tons (TW pp.38, 40): the same however many have fallen (p.223).
pub fn tons(m: &Mech) -> f64 {
    let d = m.infantry().expect("infantry");
    match d.mechanized {
        _ if d.suits => d.strength as f64,
        Some(Motive::Hover) => 20.0,
        Some(Motive::Wheeled) => 24.0,
        Some(_) => 28.0,
        None if m.base_jump_mp > 0 => 4.0,
        None if d.motorized => 6.0,
        None => 3.0,
    }
}

/// How `u` could travel with `carrier`, wherever the two are: Some(false) inside, Some(true) on the outside.
pub fn room(b: &Battle, u: UnitId, carrier: UnitId) -> Option<bool> {
    let (m, c) = (&b.units[u], &b.units[carrier]);
    if m.proto().is_some() {
        return clamp_room(b, u, carrier).map(|_| true);
    }
    let d = m.infantry()?;
    if d.craft.is_some() || d.beast.is_some() || u == carrier || m.team != c.team || m.destroyed || c.destroyed || c.class() == Class::Infantry || attached(b, u) {
        return None;
    }
    if let Some(v) = c.vehicle() {
        let taken: f64 = load(b, carrier).into_iter().filter(|&x| !of(&b.units[x]).unwrap().outside).map(|x| tons(&b.units[x])).sum();
        // mechanized platoons fit only in the largest vehicles (TW p.223)
        if tons(m) <= v.troop_space - taken && (d.mechanized.is_none() || c.mass.unwrap_or(0) > 100) {
            return Some(false);
        }
    }
    let places = if c.vehicle().is_some_and(|v| v.six_sided()) { 2 } else { 1 };
    if !d.rides || riders(b, carrier).len() >= places || c.proto().is_some() {
        return None;
    }
    match c.vehicle() {
        None if crate::airmech::air(c) => None, // (IO p.106)
        None => (c.omni || d.clamps && compute_walk_mp(c) > 1).then_some(true),
        // nothing that rides on a vehicle's outside may fly with it (p.227); a ship's deck is no handhold
        Some(v) => (matches!(v.motive, Motive::Tracked | Motive::Wheeled | Motive::Hover) && !v.support && (v.omni || d.clamps && compute_walk_mp(c) > 1)).then_some(true),
    }
}

/// A ProtoMech with a magnetic clamp rides a 'Mech (IO p.66): two on its centre torso, front and back, or one of over 9 tons on the front. Where it would
/// go: true on the back. Battle armor and ProtoMechs do not share a 'Mech. No quad carries the clamp, and a torso critical breaks it (IO p.66).
fn clamp_room(b: &Battle, u: UnitId, carrier: UnitId) -> Option<bool> {
    let (m, c) = (&b.units[u], &b.units[carrier]);
    let d = m.proto()?;
    if !d.clamps || d.quad || d.glider.is_some() || d.crossed(crate::proto::TORSO) > 0 || m.team != c.team || m.destroyed || c.destroyed || attached(b, u) || c.vehicle().is_some() || c.kind_data.is_some() || crate::airmech::air(c) {
        return None;
    }
    let on = riders(b, carrier);
    let heavy = |x: UnitId| b.units[x].proto().is_some_and(|p| p.tons > 9);
    if on.iter().any(|&x| b.units[x].proto().is_none() || heavy(x)) || on.len() >= if heavy(u) { 1 } else { 2 } {
        return None;
    }
    Some(on.iter().any(|&x| b.units[x].proto().unwrap().aboard.is_some_and(|a| !a.1)))
}

/// What the riding ProtoMechs weigh to their carrier: an OmniMech takes 3 tons off each (IO p.66).
fn weigh(b: &mut Battle, carrier: UnitId) {
    let off = if b.units[carrier].omni { 3 } else { 0 };
    let tons: i64 = load(b, carrier).iter().filter_map(|&x| b.units[x].proto()).map(|p| (p.tons - off).max(0)).sum();
    b.units[carrier].hauls = tons as f64;
}

fn can_ride(m: &Mech) -> bool {
    m.infantry().is_some() || m.proto().is_some_and(|d| d.clamps)
}

/// Infantry that cannot live in this hex; a ProtoMech goes wherever its carrier did.
fn may_stand_at(b: &Battle, u: UnitId, hex: &str) -> bool {
    b.units[u].infantry().is_none_or(|d| infantry::may_stand(d, &b.board.hexes[hex]))
}

fn name(b: &Battle, u: UnitId) -> String {
    b.units[u].name_of()
}

/// Who could start aboard whom, or be hitched behind whom, and who goes where when nobody chooses (the set-up window's lists; reads only). For each unit:
/// None, or (every carrier or tractor of its side that has a place for it, the one the engine picks).
pub fn at_start(b: &mut Battle) -> Vec<Option<(Vec<UnitId>, Option<UnitId>)>> {
    let n = b.units.len();
    let open: Vec<Option<Vec<UnitId>>> = (0..n).map(|u| {
        let trailer = b.units[u].vehicle().is_some_and(|v| v.trailer);
        (trailer || can_ride(&b.units[u])).then(|| (0..n).filter(|&c| if trailer { crate::tow::can_take(b, c, u) } else { room(b, u, c).is_some() }).collect())
    }).collect();
    for m in b.units.iter_mut() {
        m.starts_with = None;
    }
    crate::tow::hitch_at_start(b);
    load_at_start(b);
    open.into_iter().enumerate().map(|(u, o)| o.map(|o| (o, of(&b.units[u]).map(|a| a.carrier).or_else(|| crate::tow::tractor_of(&b.units[u]))))).collect()
}

/// `u` goes aboard.
fn board(b: &mut Battle, u: UnitId, carrier: UnitId, outside: bool) {
    if let Some(rear) = clamp_room(b, u, carrier) {
        b.units[u].proto_mut().unwrap().aboard = Some((carrier, rear));
        b.units[u].hex = b.units[carrier].hex.clone();
        b.units[carrier].ridden = Some(false); // (its MP go by the weight instead)
        weigh(b, carrier);
        return;
    }
    b.units[u].infantry_mut().unwrap().aboard = Some(Aboard { carrier, outside });
    b.units[u].hex = b.units[carrier].hex.clone();
    if outside {
        // a carrier that is no Omni is slowed by a Walking or Cruising MP (p.227)
        let c = &b.units[carrier];
        let slows = !(c.omni || c.vehicle().is_some_and(|v| v.omni));
        b.units[carrier].ridden = Some(slows);
    }
}

/// `u` is no longer aboard: on the ground (or falling) where its carrier is. It does nothing more this turn (p.224) and counts as having moved no hexes,
/// with a jump's +1 out of a flying VTOL (p.225).
fn alight(b: &mut Battle, u: UnitId, jumped: bool) {
    let a = of(&b.units[u]).unwrap();
    if let Some(d) = b.units[u].proto_mut() {
        d.aboard = None;
    } else {
        b.units[u].infantry_mut().unwrap().aboard = None;
    }
    if b.units[u].proto().is_some() {
        weigh(b, a.carrier);
    }
    if a.outside && riders(b, a.carrier).is_empty() {
        b.units[a.carrier].ridden = None;
    }
    if b.units[u].home_edge_row.is_none() {
        b.units[u].home_edge_row = b.units[a.carrier].home_edge_row.clone();
    }
    let turn = b.units[a.carrier].turn_number.max(b.units[u].turn_number);
    if let Some(d) = b.units[u].proto_mut() {
        d.thrown = Some(turn);
    } else {
        b.units[u].infantry_mut().unwrap().thrown = Some(turn);
    }
    let m = &mut b.units[u];
    m.turn_number = turn;
    m.move_fc = 0;
    m.mp_spent = 0;
    m.move_mode = if jumped { "Jump" } else { "Stand Still" }.to_string();
}

/// Before the units are placed: whoever was given a carrier in the set-up goes aboard it; then, with the setting LOAD_CARRIERS, whoever fits goes aboard,
/// the slowest first. Troop space is filled before handholds.
pub fn load_at_start(b: &mut Battle) {
    if crate::hex_share::mechs_only(b) {
        return;
    }
    for u in 0..b.units.len() {
        let Some(want) = b.units[u].starts_with.clone().filter(|w| !w.is_empty() && can_ride(&b.units[u])) else { continue };
        let carrier = (0..b.units.len()).find(|&c| b.units[c].side_name.as_ref() == Some(&want));
        match carrier.and_then(|c| room(b, u, c).map(|outside| (c, outside))) {
            Some((c, outside)) => {
                board(b, u, c, outside);
                b.log(format!("  Deployment: {} starts {} {} (TW pp.223-227).", name(b, u), if outside { "on the outside of" } else { "aboard" }, name(b, c)));
            }
            None => b.log(format!("  Deployment: {} was to start aboard {}, which has no room for it: it starts on the ground (TW pp.223-227).", name(b, u), want)),
        }
    }
    if !(b.cfg.has("LOAD_CARRIERS") && b.cfg.b("LOAD_CARRIERS")) {
        return;
    }
    let mut waiting: Vec<UnitId> = (0..b.units.len()).filter(|&u| can_ride(&b.units[u]) && b.units[u].starts_with.is_none() && !attached(b, u)).collect();
    waiting.sort_by_key(|&u| compute_walk_mp(&b.units[u]).max(b.units[u].base_jump_mp));
    for outside in [false, true] {
        for &u in &waiting {
            if attached(b, u) {
                continue;
            }
            // the tightest fit: a big carrier stays free for a big platoon
            let berth = (0..b.units.len()).filter(|&c| room(b, u, c) == Some(outside)).min_by_key(|&c| b.units[c].vehicle().map_or(0, |v| v.troop_space as i64));
            if let Some(c) = berth {
                board(b, u, c, outside);
                b.log(format!("  Deployment: {} starts {} {} (TW pp.223-227).", name(b, u), if outside { "on the outside of" } else { "aboard" }, name(b, c)));
            }
        }
    }
}

// ---- the end of the carrier's move --------------------------------------------------------------------------------------
/// The hexes beside a large support vehicle, at its own level, where `u` could stand: infantry gets on and off it there, not in its hex (TW pp.207, 224).
fn beside(b: &mut Battle, carrier: UnitId, u: UnitId) -> Vec<String> {
    let Some(hex) = b.units[carrier].hex.clone() else { return Vec::new() };
    let level = b.board.hexes[&hex].level;
    let near: Vec<String> = (0..6).filter_map(|d| crate::movement_attacks::neighbour(&hex, d)).filter(|l| b.board.hexes.get(l).is_some_and(|h| h.level == level && infantry::may_stand(b.units[u].infantry().unwrap(), h))).collect();
    let full = crate::hex_share::full_labels(b, u);
    near.into_iter().filter(|l| !full.contains(l)).collect()
}

/// Who may get off here (TW pp.224-225).
pub fn may_leave(b: &mut Battle, carrier: UnitId) -> Vec<UnitId> {
    let c = &b.units[carrier];
    let Some(hex) = c.hex.clone() else { return Vec::new() };
    if c.destroyed || c.charging.is_some() || c.dfa.is_some() || c.airborne().is_some() && !c.aloft() {
        return Vec::new();
    }
    if crate::hex_geometry::is_inside_label(&hex) && !c.indoors {
        return Vec::new(); // nobody but a 'Mech goes into a building (buildings.rs `goes_in`)
    }
    let flies = c.aloft();
    if !flies && c.vehicle().is_some_and(|v| v.large_support()) {
        return load(b, carrier).into_iter().filter(|&u| !beside(b, carrier, u).is_empty()).collect();
    }
    load(b, carrier).into_iter().filter(|&u| {
        may_stand_at(b, u, &hex) && (!flies || b.units[u].base_jump_mp > 0 && b.units[u].infantry().is_some_and(infantry::may_jump))
    }).collect::<Vec<_>>().into_iter().filter(|&u| !crate::hex_share::full_labels(b, u).contains(&hex)).collect()
}

/// Who may get on here: units in the carrier's hex that have not moved, while it has the MP (TW p.224).
pub fn may_board(b: &Battle, carrier: UnitId) -> Vec<Berth> {
    let c = &b.units[carrier];
    if c.destroyed || c.hex.is_none() || c.charging.is_some() || c.dfa.is_some() || c.airborne().is_some() || c.prone {
        return Vec::new();
    }
    let budget = if c.move_mode == "Run" { crate::mech_state::compute_running_mp(c) } else { compute_walk_mp(c) };
    let still = budget == 0; // one that cannot move this turn still takes one unit on
    if budget - c.mp_spent < 1 && !still || c.move_mode == "Jump" {
        return Vec::new();
    }
    let large = c.vehicle().is_some_and(|v| v.large_support());
    let level = |m: &Mech| m.hex.as_ref().and_then(|h| b.board.hexes.get(h)).map(|h| h.level);
    let next_to = |u: UnitId| large && b.units[u].infantry().is_some() && level(&b.units[u]) == level(c) && crate::forces::distance(b, u, carrier) == Some(1);
    (0..b.units.len())
        .filter(|&u| (b.units[u].hex == c.hex || next_to(u)) && !b.units[u].moved_this_turn && !crate::anti_mech::thrown_now(&b.units[u]))
        .filter_map(|u| room(b, u, carrier).map(|outside| Berth { unit: u, outside }))
        .collect()
}

/// How far the unit's weapons reach, in hexes.
fn reach(m: &Mech) -> i64 {
    if m.proto().is_some() {
        return crate::damage_resolution::get_weapons(m).into_iter().filter_map(|w| m.items[w].weapon_range.as_ref().map(|r| r.long)).max().unwrap_or(0);
    }
    let d = m.infantry().unwrap();
    d.guns.iter().map(|g| (1..=30).rev().find(|&r| matches!(crate::infantry_fire::range_mod(m, g.item, r), Some(Some(_)))).unwrap_or(0))
        .chain(d.pieces.iter().filter(|p| infantry::manned(m, p.item)).filter_map(|p| m.items[p.item].weapon_range.as_ref().map(|r| r.long)))
        .max().unwrap_or(0)
}

fn nearest_enemy(b: &mut Battle, u: UnitId) -> Option<i64> {
    crate::forces::enemies_of(b, u).into_iter().filter_map(|e| crate::forces::distance(b, u, e)).min()
}

/// STUB for every bot: which passenger gets off. One gets off when it could have an enemy in range after a move of its own next turn, or when its
/// carrier can no longer move.
pub fn stub_unload(b: &mut Battle, carrier: UnitId, open: &[UnitId]) -> Option<UnitId> {
    let stuck = is_immobile(&b.units[carrier]);
    let mut best: Option<(i64, UnitId)> = None;
    for &u in open {
        let Some(far) = nearest_enemy(b, u) else { continue };
        let own = reach(&b.units[u]) + compute_walk_mp(&b.units[u]).max(b.units[u].base_jump_mp);
        if (stuck || far <= own) && best.is_none_or(|(o, _)| own > o) {
            best = Some((own, u));
        }
    }
    best.map(|x| x.1)
}

/// STUB for every bot: who gets on. Only a unit that would need more than two turns on foot to have an enemy in range.
pub fn stub_board(b: &mut Battle, carrier: UnitId, open: &[Berth]) -> Vec<UnitId> {
    if is_immobile(&b.units[carrier]) {
        return Vec::new();
    }
    let mut out = Vec::new();
    for o in open {
        let u = o.unit;
        let mp = compute_walk_mp(&b.units[u]).max(b.units[u].base_jump_mp);
        if nearest_enemy(b, u).is_some_and(|far| far > reach(&b.units[u]) + 2 * mp) {
            out.push(u);
        }
    }
    out
}

/// The end of `carrier`'s move: its passengers get off, or others get on.
pub fn end_of_move(b: &mut Battle, carrier: UnitId, bots: &mut dyn crate::orchestrator::BotSet, cut_short: bool) {
    if crate::hex_share::mechs_only(b) || b.is_destroyed(carrier) || b.units[carrier].hex.is_none() || b.units[carrier].class() == Class::Infantry {
        return;
    }
    sync(b);
    let mut left = false;
    if !cut_short && b.units.iter().any(|m| of(m).is_some_and(|a| a.carrier == carrier)) {
        let open = may_leave(b, carrier);
        if !open.is_empty() {
            if let Some(u) = bots.choose_unload(b, carrier, &open).filter(|u| open.contains(u)) {
                let flies = b.units[carrier].aloft();
                alight(b, u, flies);
                left = true;
                if !flies && b.units[carrier].vehicle().is_some_and(|v| v.large_support()) {
                    // STUB for every bot: the hex nearest an enemy
                    let from: Vec<(i64, i64)> = crate::forces::enemies_of(b, u).into_iter().filter_map(|e| b.units[e].hex.as_deref().and_then(|h| crate::hex_geometry::parse_hex_label(h).ok())).collect();
                    let far = |l: &String| crate::hex_geometry::parse_hex_label(l).map_or(i64::MAX, |x| from.iter().map(|&e| crate::los::hex_distance(x, e)).min().unwrap_or(0));
                    b.units[u].hex = beside(b, carrier, u).into_iter().min_by_key(|l| (far(l), l.clone()));
                }
                let (n, c, h) = (name(b, u), name(b, carrier), b.units[u].hex.clone().unwrap_or_default());
                b.log(format!("  [Movement] {} {} {} at {}: no move and no attack for the rest of the turn (TW pp.224-225).", n, if flies { "jumps out of" } else { "gets off" }, c, h));
            }
        }
    }
    let open = may_board(b, carrier);
    if left || open.is_empty() {
        return;
    }
    for u in bots.choose_board(b, carrier, &open) {
        // (each one on takes an MP and room, so what is open is asked again)
        let Some(o) = may_board(b, carrier).into_iter().find(|o| o.unit == u) else { continue };
        board(b, u, carrier, o.outside);
        let spent = if is_immobile(&b.units[carrier]) { 0 } else { 1 };
        b.units[carrier].mp_spent += spent;
        b.log(format!("  [Movement] {} gets {} {}: all its MP, and {} of the carrier's (TW p.224).", name(b, u), if o.outside { "on the outside of" } else { "into" }, name(b, carrier), spent));
        if compute_walk_mp(&b.units[carrier]) == 0 {
            return;
        }
    }
}

/// Battle armor on the target makes a swarm harder (Swarm Attack Modifiers Table, TW p.221).
pub fn guard_modifier(b: &Battle, swarm: UnitId, target: UnitId) -> i64 {
    let guards = riders(b, target).into_iter().filter(|&u| b.units[u].infantry().is_some()).map(|u| infantry::alive(&b.units[u])).sum::<i64>();
    let n = infantry::alive(&b.units[swarm]);
    let row = if b.units[swarm].is_platoon() { match n { 28.. => 1, 24.. => 2, 21.. => 3, 18.. => 4, _ => 5 } } else { 6 - n.clamp(1, 6) };
    // each row down and each guard more is a point, from +0
    if guards == 0 { 0 } else { (row + guards - 4).max(0) }
}

// ---- what happens to the carrier ----------------------------------------------------------------------------------------
/// The trooper's place on the carrier (Battle Armor Transport Position Table, TW p.227): (location, rear).
fn place(mech: bool, six_sided: bool, trooper: usize) -> (&'static str, bool) {
    if six_sided {
        // the table's sides, each trooper of a pair on its own half (our reading: the table has one word for both)
        return (["Front Right", "Rear Right", "Front Left", "Rear Left"].get(trooper - 1).copied().unwrap_or("Rear"), false);
    }
    match (mech, trooper) {
        (true, 1) => ("Right Torso", false),
        (true, 2) => ("Left Torso", false),
        (true, 3) => ("Right Torso", true),
        (true, 4) => ("Left Torso", true),
        (true, 5) => ("Center Torso", true),
        (true, _) => ("Center Torso", false),
        (false, 1 | 2) => ("Right", false),
        (false, 3 | 4) => ("Left", false),
        (false, _) => ("Rear", false),
    }
}

/// The living troopers at a place of the carrier; `rear` None: front and rear alike.
fn troopers_at(b: &Battle, carrier: UnitId, u: UnitId, loc: &str, rear: Option<bool>) -> Vec<usize> {
    let mech = b.units[carrier].vehicle().is_none();
    let six = b.units[carrier].vehicle().is_some_and(|v| v.six_sided());
    let m = &b.units[u];
    if let Some((_, back)) = m.proto().and_then(|d| d.aboard) {
        // the whole ProtoMech, as one "trooper" (IO p.66)
        return if loc == "Center Torso" && rear.is_none_or(|x| x == back) { vec![0] } else { Vec::new() };
    }
    (1..=m.infantry().unwrap().strength as usize)
        .filter(|&t| suit_alive(m, t) && { let (l, r) = place(mech, six, t); l == loc && (!mech || rear.is_none_or(|x| x == r)) })
        .collect()
}

/// The weapons a carrier cannot fire because someone hangs in front of them (TW p.226).
pub fn covered(b: &Battle, carrier: UnitId) -> Vec<ItemId> {
    let on = riders(b, carrier);
    let m = &b.units[carrier];
    let mech = m.vehicle().is_none();
    let mut out = Vec::new();
    for w in crate::damage_resolution::get_weapons(m) {
        let rear = m.items[w].rear_mounted;
        let hidden = m.crits.iter().any(|(loc, slots)| slots.iter().any(|s| matches!(s, crate::equipment::Slot::Item(i) if *i == w)) && on.iter().any(|&u| !troopers_at(b, carrier, u, loc, if mech { Some(rear) } else { None }).is_empty()));
        if hidden {
            out.push(w);
        }
    }
    out
}

/// A hit on a place where battle armor rides (TW pp.227-228): 1D6 for each trooper there, 5 or 6 strikes that one first. Returns what is left.
pub fn shield_hit(b: &mut Battle, carrier: UnitId, loc: &str, rear: bool, damage: i64, kind: DamageType) -> i64 {
    let mut left = damage;
    let there: Vec<(UnitId, usize)> = riders(b, carrier).into_iter().flat_map(|u| troopers_at(b, carrier, u, loc, Some(rear)).into_iter().map(move |t| (u, t))).collect();
    for (u, t) in there {
        if left <= 0 {
            break;
        }
        if b.units[u].proto().is_some() {
            // half the damage (round down) to the 'Mech, the rest to the ProtoMech, which comes off (IO p.66)
            let mine = left - left / 2;
            left /= 2;
            b.log(format!("      {} rides there: it takes {} of the hit and comes off (IO p.66).", name(b, u), mine));
            alight(b, u, false);
            proto_hit(b, u, mine, kind);
            continue;
        }
        let die = b.pick_number(6);
        let hit = die >= 5;
        b.log(format!("      Trooper {} of {} rides there: 1D6 {}, the hit {} (TW p.227).", t, name(b, u), die, if hit { "strikes it first" } else { "misses it" }));
        if hit {
            let holds = b.units[u].locations[&infantry::suit_name(t)].armor.f() as i64 + 1;
            infantry::hurt_suit(b, u, t, left, kind);
            left = if suit_alive(&b.units[u], t) { 0 } else { (left - holds).max(0) };
        }
    }
    left
}

/// Damage to a rider at a random location, near misses rolled again (IO p.66).
fn proto_hit(b: &mut Battle, u: UnitId, damage: i64, kind: DamageType) {
    crate::proto::new_attack(b, u);
    for _ in 0..20 {
        let roll = b.roll_2d6();
        if let Some(loc) = crate::proto::location_for(&b.units[u], roll, false) {
            b.log(format!("      ProtoMech Hit Location Table roll {}: {}.", roll, loc));
            crate::damage_resolution::apply_damage(b, u, loc, crate::pyfmt::Num::I(damage), "armor", kind);
            return;
        }
    }
}

/// The carrying 'Mech falls: its riders are knocked off as a swarm would be (TW pp.222, 227).
pub fn carrier_fell(b: &mut Battle, carrier: UnitId) {
    for u in riders(b, carrier).into_iter().filter(|&u| b.units[u].proto().is_some()).collect::<Vec<_>>() {
        alight(b, u, false);
        b.units[u].hex = b.units[carrier].hex.clone();
        let hurt = b.roll_2d6();
        b.log(format!("    {} is knocked off by the fall: 2D6 = {} damage, and it does nothing more this turn (TW p.222; IO p.66).", name(b, u), hurt));
        proto_hit(b, u, hurt, DamageType::Impact);
    }
    let Some(&u) = riders(b, carrier).first() else { return }; // (only a 'Mech falls, and it carries one)
    alight(b, u, false);
    b.units[u].hex = b.units[carrier].hex.clone();
    b.log(format!("    {} is knocked off by the fall: it does nothing more this turn (TW p.222).", name(b, u)));
    if !drowns(b, u) {
        let hurt = b.roll_2d6();
        b.log(format!("    2D6 = {} damage to it.", hurt));
        infantry_hit(b, u, hurt);
        make_room(b, u);
    }
}

/// A carrier walking into a building hex brushes against it (TW p.227): 1D6 for each unit riding, 1-3 one 1D6 hit and it holds on, 4-6 it is knocked
/// off there and takes 2D6.
pub fn brush_in_building(b: &mut Battle, carrier: UnitId, label: &str) {
    for u in riders(b, carrier) {
        let die = b.pick_number(6);
        let off = die >= 4;
        let hurt = if off { b.roll_2d6() } else { b.pick_number(6) };
        b.log(format!("    {} rides into the building: 1D6 {} - {}, {} damage (TW p.227).", name(b, u), die, if off { "knocked off" } else { "it holds on" }, hurt));
        if off {
            alight(b, u, false);
            b.units[u].hex = Some(label.to_string());
        }
        if b.units[u].proto().is_some() {
            proto_hit(b, u, hurt, DamageType::Impact);
        } else {
            infantry_hit(b, u, hurt);
        }
    }
}

/// The carrying LAM has changed form: its riders are forced off as if they fell two levels (IO p.106). False: it carried none.
pub fn carrier_converts(b: &mut Battle, carrier: UnitId) -> bool {
    let Some(&u) = riders(b, carrier).first() else { return false };
    alight(b, u, false);
    b.units[u].hex = b.units[carrier].hex.clone();
    b.log(format!("    {} is forced off by the change of form: it does nothing more this turn (IO p.106).", name(b, u)));
    if b.units[u].infantry().is_some() && !drowns(b, u) {
        crate::infantry_fire::drop_down(b, u, 2);
        make_room(b, u);
    }
    true
}

/// The carrier was damaged by a slide, a collision or being pushed (TW p.224): 1D6 for each unit inside, 5 or 6 is a point of damage.
pub fn shaken_about(b: &mut Battle, carrier: UnitId) {
    if b.units[carrier].vehicle().is_none() || b.units[carrier].destroyed {
        return;
    }
    for u in load(b, carrier).into_iter().filter(|&u| !of(&b.units[u]).unwrap().outside).collect::<Vec<_>>() {
        let die = b.pick_number(6);
        b.log(format!("    {} is thrown about inside: 1D6 {} - {} (TW p.224).", name(b, u), die, if die >= 5 { "1 point of damage" } else { "no harm" }));
        if die >= 5 {
            infantry_hit(b, u, 1);
        }
    }
}

/// The Cargo/Infantry critical hit: one unit inside, at random, takes the whole blow as if it had been the target (TW p.194).
pub fn cargo_hit(b: &mut Battle, carrier: UnitId, blow: i64, kind: DamageType) {
    let inside: Vec<UnitId> = load(b, carrier).into_iter().filter(|&u| !of(&b.units[u]).unwrap().outside).collect();
    if inside.is_empty() {
        return;
    }
    let u = inside[if inside.len() == 1 { 0 } else { b.pick_number(inside.len() as i64) as usize - 1 }];
    b.log(format!("        {} inside takes the blow: {} damage (TW p.194).", name(b, u), blow));
    crate::infantry_fire::new_attack(b, u);
    if b.units[u].is_platoon() {
        crate::infantry_fire::blow_inside(b, u, blow, kind);
    } else {
        crate::infantry_fire::struck(b, u, blow, kind, "", false);
    }
}

fn drowns(b: &mut Battle, u: UnitId) -> bool {
    let Some(hex) = b.units[u].hex.clone() else { return false };
    if infantry::may_stand(b.units[u].infantry().unwrap(), &b.board.hexes[&hex]) {
        return false;
    }
    b.log(format!("    {} cannot live in {} (TW p.224).", name(b, u), hex));
    wipe(b, u);
    true
}

/// Too many units where a carrier died: the infantry moves to the neighbouring hex that costs the least, or is lost (TW p.224).
fn make_room(b: &mut Battle, u: UnitId) {
    let Some(hex) = b.units[u].hex.clone() else { return };
    if b.is_destroyed(u) || !crate::hex_share::full_labels(b, u).contains(&hex) {
        return;
    }
    let full = crate::hex_share::full_labels(b, u);
    let d = b.units[u].infantry().unwrap().clone();
    let mut open: Vec<(i64, String)> = (0..6)
        .filter_map(|dir| crate::movement_attacks::neighbour(&hex, dir))
        .filter(|l| b.board.hexes.contains_key(l) && !full.contains(l) && infantry::may_stand(&d, &b.board.hexes[l]))
        .filter_map(|l| infantry::step_cost(Some(&b.board.hexes[&hex]), &b.board.hexes[&l], infantry::ground_limit(&d), d.mechanized).map(|c| (c, l)))
        .collect();
    open.sort();
    let Some(cheap) = open.first().map(|o| o.0) else {
        b.log(format!("    No room for {} in {} or beside it: lost (TW p.224).", name(b, u), hex));
        wipe(b, u);
        return;
    };
    open.retain(|o| o.0 == cheap);
    let to = open[if open.len() == 1 { 0 } else { b.pick_number(open.len() as i64) as usize - 1 }].1.clone();
    b.log(format!("    No room for {} in {}: it goes to {} (TW p.224).", name(b, u), hex, to));
    b.units[u].hex = Some(to);
}

/// A flying carrier came down in one piece (TW p.224): 1 to 3 on 1D6 and the unit inside lives on, on the ground.
pub fn crashed(b: &mut Battle, carrier: UnitId) {
    for u in load(b, carrier) {
        let die = b.pick_number(6);
        b.log(format!("    {} was aboard: 1D6 {} - {} (TW p.224).", name(b, u), die, if die <= 3 { "it survives" } else { "lost" }));
        alight(b, u, false);
        if die > 3 {
            wipe(b, u);
        } else if !drowns(b, u) {
            make_room(b, u);
        }
    }
    b.units[carrier].vehicle_mut().unwrap().loaded = false;
}

/// The nearest dry land a jump reaches from a sinking ship (TW p.225).
fn ashore(b: &mut Battle, u: UnitId) -> Option<String> {
    let d = b.units[u].infantry().unwrap().clone();
    if b.units[u].base_jump_mp == 0 || !infantry::may_jump(&d) {
        return None;
    }
    let from = crate::forces::hex_xy(b, u)?;
    let (mp, full) = (b.units[u].base_jump_mp, crate::hex_share::full_labels(b, u));
    let mut open: Vec<(i64, String)> = b.board.hexes.iter()
        .filter(|(l, h)| !h.interior && infantry::may_stand(&d, h) && !full.contains(l))
        .map(|(l, _)| (crate::los::hex_distance(from, crate::hex_geometry::parse_hex_label(l).unwrap()), l.clone()))
        .filter(|(far, _)| *far <= mp)
        .collect();
    open.sort();
    open.into_iter().next().map(|o| o.1)
}

/// The end of the carrier: who gets out of it (the table on TW p.223; mechanized battle armor, p.228).
fn carrier_gone(b: &mut Battle, u: UnitId, a: Aboard) {
    let c = a.carrier;
    let (motive, up, tmm) = (b.units[c].vehicle().map(|v| v.motive), b.units[c].airborne().is_some(), b.units[c].move_fc);
    let crashed = b.units[c].vehicle().is_some_and(|v| v.flight.is_some_and(|f| f.crashed_turn == Some(b.units[c].turn_number)));
    let ship = matches!(motive, Some(Motive::Naval | Motive::Hydrofoil | Motive::Submarine));
    let boom = b.units[c].cause_of_death.as_deref().is_some_and(|x| x.contains("Ammo") || x.contains("Fuel"));
    let nowhere = b.units[c].hex.is_none() || b.units[c].cause_of_death.as_deref().is_some_and(|x| x.contains("off the") || x.contains("Off the") || x.contains("Withdr") || x.contains("Could Not Enter"));
    b.units[u].hex = b.units[c].hex.clone();
    alight(b, u, false);
    let (what, limit) = if a.outside { ("rode on", 2) } else if ship { ("was aboard", 1) } else { ("was aboard", 4) };
    if nowhere || !a.outside && (up || crashed || ship && boom) {
        b.log(format!("    {} {} {}: lost with it (TW p.224).", name(b, u), what, name(b, c)));
        wipe(b, u);
        return;
    }
    let shore = if ship { ashore(b, u) } else { None };
    if ship && shore.is_none() {
        b.log(format!("    {} was aboard {} and cannot reach land: lost with it (TW p.224).", name(b, u), name(b, c)));
        wipe(b, u);
        return;
    }
    let die = b.pick_number(6);
    b.log(format!("    {} {} {}: 1D6 {} - {} (TW pp.223, 228).", name(b, u), what, name(b, c), die, if die <= limit { "it survives" } else { "lost with it" }));
    if die > limit && b.units[u].proto().is_some() {
        proto_hit(b, u, 1000, DamageType::Hazard);
    } else if die > limit {
        wipe(b, u);
        return;
    }
    if let Some(l) = shore {
        b.log(format!("    It jumps to {} (TW p.225).", l));
        b.units[u].hex = Some(l);
        b.units[u].move_mode = "Jump".to_string();
        return;
    }
    if a.outside {
        b.units[u].move_fc = tmm; // this turn it counts as moving as its carrier did
    }
    if b.units[u].infantry().is_some() && !drowns(b, u) {
        make_room(b, u);
    }
}

/// Keeps passengers with their carriers, and settles what became of a carrier: called after every move and phase.
pub fn sync(b: &mut Battle) {
    if crate::hex_share::mechs_only(b) {
        return;
    }
    crate::tow::sync(b);
    for u in 0..b.units.len() {
        let Some(a) = of(&b.units[u]) else { continue };
        if a.outside && b.units[u].infantry().is_some() {
            // whoever rode on a place that is gone went with it (TW p.228)
            let lost: Vec<String> = b.units[a.carrier].locations.iter().filter(|(_, l)| l.destroyed || l.structure.f() <= 0.0).map(|(n, _)| n.clone()).collect();
            for loc in lost {
                for t in troopers_at(b, a.carrier, u, &loc, None) {
                    b.log(format!("    Trooper {} of {} rode on the {} of {}: lost with it (TW p.228).", t, name(b, u), loc, name(b, a.carrier)));
                    infantry::hurt_suit(b, u, t, 1000, DamageType::Hazard);
                }
            }
        }
        if b.is_destroyed(u) {
            if let Some(d) = b.units[u].proto_mut() {
                d.aboard = None;
                weigh(b, a.carrier);
            } else {
                b.units[u].infantry_mut().unwrap().aboard = None;
            }
            if a.outside && riders(b, a.carrier).is_empty() {
                b.units[a.carrier].ridden = None;
            }
        } else if b.is_destroyed(a.carrier) {
            carrier_gone(b, u, a);
        } else {
            b.units[u].hex = b.units[a.carrier].hex.clone();
            b.units[u].facing = b.units[a.carrier].facing.clone();
        }
    }
    for c in 0..b.units.len() {
        if b.units[c].vehicle().is_some() {
            let loaded = load(b, c).into_iter().any(|u| !of(&b.units[u]).unwrap().outside);
            b.units[c].vehicle_mut().unwrap().loaded = loaded;
        }
    }
}
