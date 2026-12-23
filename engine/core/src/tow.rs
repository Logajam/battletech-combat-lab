//! Tractors and trailers (TW pp.57, 205; TM pp.98, 101). A trailer never moves by itself: hitched, it goes where its tractor goes and shares its turn;
//! left alone, or with its tractor stopped for good, it is an immobile target. Every trailer stays a unit of its own, with its own record sheet, weapons
//! and place in the lists; `VehicleData::tow` says who pulls whom.
use crate::battle::{Battle, UnitId};
use crate::mech_state::{is_immobile, Mech};
use crate::movement_attacks::neighbour;
use crate::unit_kind::{Motive, VehicleData};

/// The towing side of a vehicle.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tow {
    /// it has a hitch at its rear, or the tractor chassis (TW p.205, TM p.98)
    pub pulls: bool,
    /// a trailer: the tractor at the head of its train
    pub tractor: Option<UnitId>,
    /// a trailer: its tractor cannot move any more
    pub stopped: bool,
    /// a trailer: another hangs behind it
    pub behind: bool,
    /// a tractor: its trailers, front to back
    pub train: Vec<UnitId>,
    /// a tractor: what they weigh, and does one of them run on wheels (the train goes only where all of it can, TM p.98)?
    pub tons: f64,
    pub wheels: bool,
    /// a tractor: the hexes it came through, the newest first; the trailers that do not fit in its own hex stand there
    pub trail: Vec<String>,
}

impl Tow {
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({"pulls": self.pulls, "tractor": self.tractor, "stopped": self.stopped, "behind": self.behind, "train": self.train, "tons": self.tons, "wheels": self.wheels, "trail": self.trail})
    }

    pub fn from_json(v: &serde_json::Value) -> Tow {
        let flag = |k: &str| v[k].as_bool().unwrap_or(false);
        Tow {
            pulls: flag("pulls"),
            tractor: v["tractor"].as_u64().map(|u| u as UnitId),
            stopped: flag("stopped"),
            behind: flag("behind"),
            train: v["train"].as_array().into_iter().flatten().filter_map(|x| x.as_u64()).map(|u| u as UnitId).collect(),
            tons: v["tons"].as_f64().unwrap_or(0.0),
            wheels: flag("wheels"),
            trail: v["trail"].as_array().into_iter().flatten().filter_map(|x| x.as_str()).map(|s| s.to_string()).collect(),
        }
    }
}

/// Cruising MP with trailers behind (TW p.205): up to a quarter of the tractor's weight costs 3 MP or half of them, whichever is less; more halves it.
pub fn cruise(v: &VehicleData, mp: i64) -> i64 {
    if v.tow.train.is_empty() {
        mp
    } else if v.tow.tons > v.tons / 4.0 {
        mp / 2
    } else {
        mp - (mp / 2).min(3)
    }
}

/// The tractor that pulls `u`, if it is hitched to one.
pub fn tractor_of(m: &Mech) -> Option<UnitId> {
    m.vehicle().and_then(|v| v.tow.tractor)
}

/// The trailers behind `u` that still stand, front to back.
pub fn train_of(b: &Battle, u: UnitId) -> Vec<UnitId> {
    b.units[u].vehicle().map(|v| v.tow.train.clone()).unwrap_or_default()
}

fn large(b: &Battle, u: UnitId) -> bool {
    b.units[u].vehicle().is_some_and(|v| v.large)
}

/// The train's trailers by the hexes they stand in (TW p.57): the first small or medium one in the tractor's own hex, the others two to a hex behind it,
/// a large one in a hex of its own.
fn groups(b: &Battle, train: &[UnitId]) -> Vec<Vec<UnitId>> {
    let mut out: Vec<Vec<UnitId>> = vec![Vec::new()];
    for (i, &t) in train.iter().enumerate() {
        let last = out.last().unwrap();
        let joins = !large(b, t) && if out.len() == 1 { i == 0 } else { last.len() == 1 && !large(b, last[0]) };
        if joins {
            out.last_mut().unwrap().push(t);
        } else {
            out.push(vec![t]);
        }
    }
    out
}

/// Does `u` count for the room in its hex (TW p.57)? A trailer in its tractor's hex is part of the tractor, and two in a hex are one vehicle.
pub fn takes_room(b: &Battle, u: UnitId) -> bool {
    let Some(head) = tractor_of(&b.units[u]) else { return true };
    let train = train_of(b, head);
    let g = groups(b, &train);
    !g[0].contains(&u) && g.iter().any(|x| x.first() == Some(&u))
}

fn name(b: &Battle, u: UnitId) -> String {
    b.units[u].side_name.clone().unwrap_or_default()
}

/// May `head`, with what it already pulls, take `u` on (TW p.205, TM p.98)?
pub fn can_take(b: &Battle, head: UnitId, u: UnitId) -> bool {
    let (Some(h), Some(t)) = (b.units[head].vehicle(), b.units[u].vehicle()) else { return false };
    let ground = |v: &VehicleData| matches!(v.motive, Motive::Tracked | Motive::Wheeled);
    if h.trailer || !h.tow.pulls || !t.trailer || t.tow.tractor.is_some() || !ground(h) || !ground(t) || b.units[head].team != b.units[u].team || is_immobile(&b.units[head]) {
        return false;
    }
    if h.tow.train.last().is_some_and(|&l| !b.units[l].vehicle().unwrap().tow.pulls) || h.tow.tons + t.tons > h.tons {
        return false;
    }
    let mut after = h.clone();
    after.tow.train.push(u);
    after.tow.tons += t.tons;
    cruise(&after, h.cruise_mp) >= 1
}

/// Puts `u` at the end of `head`'s train.
pub fn hitch(b: &mut Battle, head: UnitId, u: UnitId) {
    let (tons, wheels) = { let t = b.units[u].vehicle().unwrap(); (t.tons, t.motive == Motive::Wheeled) };
    let h = &mut b.units[head].vehicle_mut().unwrap().tow;
    let last = h.train.last().copied();
    h.train.push(u);
    h.tons += tons;
    h.wheels |= wheels;
    b.units[u].vehicle_mut().unwrap().tow.tractor = Some(head);
    if let Some(l) = last {
        b.units[l].vehicle_mut().unwrap().tow.behind = true;
    }
}

/// Before the units are placed: every trailer goes behind a tractor of its side that can pull it, those that can pull others first, then the heaviest;
/// the tractor that keeps the most of its speed is taken. One the set-up gave a tractor (or none) goes there.
pub fn hitch_at_start(b: &mut Battle) {
    let mut waiting: Vec<UnitId> = (0..b.units.len()).filter(|&u| b.units[u].vehicle().is_some_and(|v| v.trailer && v.tow.tractor.is_none())).collect();
    waiting.sort_by_key(|&u| { let v = b.units[u].vehicle().unwrap(); (!v.tow.pulls, -(v.tons * 1000.0) as i64) });
    for u in waiting {
        let left = |b: &Battle, h: UnitId| { let mut v = b.units[h].vehicle().unwrap().clone(); v.tow.train.push(u); v.tow.tons += b.units[u].vehicle().unwrap().tons; cruise(&v, v.cruise_mp) };
        let want = b.units[u].starts_with.clone();
        if want.as_deref() == Some("") {
            b.log(format!("  Deployment: {} is left without a tractor: it stays where it is placed, an immobile target (TW p.205).", name(b, u)));
            continue;
        }
        let fits = |b: &Battle, h: UnitId| h != u && can_take(b, h, u);
        let chosen = want.and_then(|w| (0..b.units.len()).find(|&h| b.units[h].side_name.as_ref() == Some(&w) && fits(b, h)));
        let head = chosen.or_else(|| (0..b.units.len()).filter(|&h| fits(b, h)).min_by_key(|&h| (-left(b, h), h)));
        match head {
            Some(h) => {
                hitch(b, h, u);
                b.log(format!("  Deployment: {} is hitched behind {} (TW p.205).", name(b, u), name(b, h)));
            }
            None => b.log(format!("  Deployment: {} is a trailer with no tractor to pull it: it stays where it is placed, an immobile target (TW p.205).", name(b, u))),
        }
    }
}

/// Lets go of the trailers from place `from` of `head`'s train on; each stands alone from now on.
fn unhitch(b: &mut Battle, head: UnitId, from: usize, why: &str) {
    let gone: Vec<UnitId> = b.units[head].vehicle_mut().unwrap().tow.train.split_off(from);
    for &u in &gone {
        let t = &mut b.units[u].vehicle_mut().unwrap().tow;
        (t.tractor, t.behind) = (None, false);
        if !b.is_destroyed(u) {
            b.log(format!("    {} is no longer pulled ({}): an immobile target (TW p.205).", name(b, u), why));
        }
    }
    let left = train_of(b, head);
    if let Some(&l) = left.last() {
        b.units[l].vehicle_mut().unwrap().tow.behind = false;
    }
    let sum: f64 = left.iter().map(|&u| b.units[u].vehicle().unwrap().tons).sum();
    let wheels = left.iter().any(|&u| b.units[u].vehicle().unwrap().motive == Motive::Wheeled);
    let h = &mut b.units[head].vehicle_mut().unwrap().tow;
    (h.tons, h.wheels) = (sum, wheels);
}

/// Every train after a move or a phase: a wreck lets go of what is behind it, and the rest stands behind its tractor.
pub fn sync(b: &mut Battle) {
    for head in 0..b.units.len() {
        if b.units[head].vehicle().is_none_or(|v| v.tow.train.is_empty()) {
            continue;
        }
        if b.is_destroyed(head) {
            unhitch(b, head, 0, "its tractor is gone");
            continue;
        }
        let train = train_of(b, head);
        if let Some(i) = train.iter().position(|&u| b.is_destroyed(u)) {
            let why = "the trailer in front of it is gone";
            unhitch(b, head, i, why);
        }
        place(b, head);
    }
}

/// Stands the train behind its tractor: along the hexes it came through, or straight behind it when it has not come far enough yet.
pub fn place(b: &mut Battle, head: UnitId) {
    let train = train_of(b, head);
    let stopped = is_immobile(&b.units[head]);
    let (hex, facing) = (b.units[head].hex.clone(), b.units[head].facing.clone());
    let edge = (b.units[head].home_edge.clone(), b.units[head].home_edge_row.clone());
    let mut trail = b.units[head].vehicle().unwrap().tow.trail.clone();
    trail.retain(|h| Some(h) != hex.as_ref());
    let (mut at, mut looks) = (hex.clone(), facing);
    for (i, group) in groups(b, &train).into_iter().enumerate() {
        if i > 0 {
            if let Some(ahead) = at.clone() {
                let turned = crate::hex_geometry::compass_to_facing(&looks).unwrap();
                let next = if trail.is_empty() { neighbour(&ahead, (turned + 3) % 6) } else { Some(trail.remove(0)) };
                let next = next.filter(|n| b.board.hexes.get(n).is_some_and(|h| !h.impassable && !h.building && h.depth.unwrap_or(0) == b.board.hexes[&ahead].depth.unwrap_or(0)));
                if let Some(n) = next {
                    // it looks at the hex in front of it
                    if let Some(f) = (0..6).find(|&f| neighbour(&n, f).as_ref() == Some(&ahead)) {
                        looks = crate::hex_geometry::facing_to_compass(f).unwrap().to_string();
                    }
                    at = Some(n);
                } // (else it closes up: no hex to stand in behind)
            }
        }
        for u in group {
            let m = &mut b.units[u];
            m.hex = at.clone();
            if at.is_none() {
                (m.home_edge, m.home_edge_row) = edge.clone(); // it walks on with its tractor
            }
            m.facing = looks.clone();
            m.vehicle_mut().unwrap().tow.stopped = stopped;
        }
    }
}

/// Notes the hexes a tractor has just come through, for the trailers that stand behind it. `from`: where it began.
pub fn moved(b: &mut Battle, head: UnitId, from: Option<&str>) {
    let n = train_of(b, head).len();
    if n == 0 {
        return;
    }
    let route: Vec<String> = from.map(|s| s.to_string()).into_iter().chain(b.moved_route.get(&head).cloned().unwrap_or_default()).collect();
    let trail = &mut b.units[head].vehicle_mut().unwrap().tow.trail;
    for h in route {
        trail.retain(|x| *x != h);
        trail.insert(0, h);
    }
    trail.truncate(n + 1);
    sync(b);
}

/// A trailer's part in its tractor's move: the same mode and hexes, for its own fire and for whoever fires at it.
pub fn follow(b: &mut Battle, u: UnitId, head: UnitId) {
    let (mode, fc, mp) = { let h = &b.units[head]; (h.move_mode.clone(), h.move_fc, h.mp_spent) };
    let m = &mut b.units[u];
    (m.move_mode, m.move_fc, m.mp_spent) = (mode.clone(), fc, mp);
    let (at, looks) = (m.hex.clone().unwrap_or_default(), m.facing.clone());
    b.log(format!("  [Movement] {}: pulled by {} to {} {}, {} ({} hexes; TW p.205).", name(b, u), name(b, head), at, looks, crate::unit_kind::mode_word(&b.units[u], &mode), fc));
}

/// Does the line between them run through the hitch of a trailer that fires (TW p.205)? Its tractor's or neighbour's hull is in the way there.
fn fires_through_hitch(trailer: &Mech, side: &str) -> bool {
    side == "front" || side == "rear" && trailer.vehicle().is_some_and(|v| v.tow.behind)
}

/// Is a hitch or another part of the train in the way of this attack (TW p.205)? In a hex with several of a train, an attack from the front can
/// only be at the first of them and one from behind only at the last.
pub fn in_the_way(b: &Battle, attacker: UnitId, target: UnitId) -> bool {
    let trains = |m: &Mech| m.vehicle().is_some_and(|v| v.tow.tractor.is_some() || !v.tow.train.is_empty());
    let (a, t) = (&b.units[attacker], &b.units[target]);
    if !trains(a) && !trains(t) || a.hex.is_none() || t.hex.is_none() || a.hex == t.hex {
        return false;
    }
    let xy = |m: &Mech| crate::hex_geometry::parse_hex_label(m.hex.as_deref().unwrap()).unwrap();
    let side_of = |of: &Mech, from: &Mech| {
        let facing = crate::hex_geometry::compass_to_facing(&of.facing).unwrap();
        crate::attack_resolution::attack_side(b, xy(from), xy(of), facing, crate::attack_resolution::los_height(from), crate::attack_resolution::los_height(of))
    };
    if tractor_of(a).is_some() && fires_through_hitch(a, side_of(a, t)) {
        return true;
    }
    if !trains(t) {
        return false;
    }
    let head = tractor_of(t).unwrap_or(target);
    let here: Vec<UnitId> = std::iter::once(head).chain(train_of(b, head)).filter(|&u| b.units[u].hex == t.hex).collect();
    here.len() > 1 && match side_of(t, a) {
        "front" => here[0] != target,
        "rear" => here[here.len() - 1] != target,
        _ => false,
    }
}

/// The weapons the train keeps from firing: those at a tractor's rear, and those at either hitched end of a trailer (TM p.98).
pub fn blocked_weapons(m: &Mech) -> Vec<crate::equipment::ItemId> {
    let Some(v) = m.vehicle() else { return Vec::new() };
    let at = |place: &str| -> Vec<crate::equipment::ItemId> {
        m.crits.get(place).into_iter().flatten().filter_map(|s| if let crate::equipment::Slot::Item(i) = s { Some(*i) } else { None }).collect()
    };
    let mut out = Vec::new();
    if !v.tow.train.is_empty() || v.tow.behind {
        out.extend(at("Rear"));
    }
    if v.tow.tractor.is_some() {
        out.extend(at("Front"));
    }
    out
}
