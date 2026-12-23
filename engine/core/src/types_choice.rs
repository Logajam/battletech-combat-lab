//! WHAT A PERSON CHOOSES FOR A VEHICLE, INFANTRY, A PROTOMECH, A QUADVEE OR A LAM when it moves (plan Sections 8 and 9): the height or depth it goes to, landing,
//! its form, driving erratically, and who gets off or on. The page shows what `offer` lists and sends back what the person picked (`set`); nothing of
//! it happens before the move is committed. Each choice is for one move (`done`). A bot's units never have an entry here: their stubs decide.
use crate::battle::{Battle, UnitId};
use crate::mech_state::{compute_running_mp, compute_walk_mp, is_immobile, Mech};
use crate::convert::Form;
use serde_json::{json, Value};

/// The choices for the unit's next move. Everything empty: it stays as it is.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct TypeChoice {
    /// the elevation it flies at, or minus the depth it swims at
    pub level: Option<i64>,
    /// the floor of the building its move ends in (its levels: the roof), for infantry and ProtoMechs (`hybrid_buildings::climb`)
    pub floor: Option<i64>,
    /// a VTOL sets down where its move ends
    pub land: bool,
    /// one of `offer`'s forms: "mech" / "vehicle" / "air" (a LAM on its jets) / "walk" (a LAM's AirMech on its legs) / "swim" / "shore"
    pub form: Option<String>,
    /// drive erratically to shake off a swarm (TW p.222)
    pub shake: bool,
    pub unload: Option<UnitId>,
    pub board: Vec<UnitId>,
}

/// Does a person decide for this unit?
pub fn person(b: &Battle, u: UnitId) -> bool {
    !b.player.units.is_empty() && b.units[u].side_name.as_ref().is_some_and(|n| b.player.is_player(n))
}

fn choice(b: &Battle, u: UnitId) -> TypeChoice {
    b.units[u].side_name.as_ref().and_then(|n| b.player.unit(n)).map(|c| c.types.clone()).unwrap_or_default()
}

/// Has this unit any of these choices at all? A 'Mech has them only as a carrier.
pub fn concerns(b: &Battle, u: UnitId) -> bool {
    !crate::hex_share::mechs_only(b) || b.units[u].shift.is_some()
}

/// Runs `f` with the unit as its next move would find it, the choices made so far applied; then everything is as it was.
pub fn looking<R>(b: &mut Battle, u: UnitId, f: impl FnOnce(&mut Battle) -> R) -> R {
    if !concerns(b, u) || !person(b, u) {
        return f(b);
    }
    let kept = b.units[u].clone();
    let turn = b.turn;
    crate::dive::choose(b, u);
    crate::convert::choose(b, u, turn);
    apply(b, u);
    let r = f(b);
    b.units[u] = kept;
    r
}

/// The levels it can go to: (the level, its MP).
fn levels(b: &Battle, u: UnitId) -> Option<(i64, &'static str, Vec<(i64, i64)>)> {
    let m = &b.units[u];
    let hex = b.board.hexes.get(m.hex.as_deref()?)?;
    let purse = compute_running_mp(m);
    let list = |from: i64, lo: i64, hi: i64| (lo..=hi).map(|l| (l, (l - from).abs())).filter(|x| x.1 <= purse).collect::<Vec<_>>();
    if let Some(f) = m.vehicle().filter(|v| v.motive.rotor()).and_then(|v| v.flight) {
        let from = f.at.unwrap_or(f.ground);
        let mut v = list(from, crate::flight::top_of(hex) + 1, crate::flight::CEILING);
        if f.at.is_none() {
            v.insert(0, (from, 0));
        }
        return Some((from, "Level", v));
    }
    if let Some(d) = m.vehicle().and_then(|v| v.dive) {
        return Some((-d.at, "Depth", list(-d.at, -hex.depth.unwrap_or(0).max(d.at), 0)));
    }
    let c = m.infantry().and_then(|d| d.craft)?;
    if !c.water {
        let from = c.at?;
        return Some((from, "Level", list(from, crate::flight::top_of(hex) + 1, crate::flight::CEILING)));
    }
    let at = c.at?;
    // (out of air: up it goes)
    let low = if c.breath.is_some_and(|n| c.held >= n) { 0 } else { hex.depth.unwrap_or(0).max(at) };
    Some((-at, "Depth", list(-at, -low, 0)))
}

/// The forms it can be in for this move: (id, the button's words, the MP the change costs, is it the one it is in).
fn forms(b: &Battle, u: UnitId) -> Vec<(&'static str, &'static str, i64, bool)> {
    let m = &b.units[u];
    if m.hex.is_none() {
        return Vec::new();
    }
    if let Some(s) = &m.shift {
        let may = crate::convert::may_change(b, u);
        if s.wing.is_none() {
            let vehicle = s.form == Form::Vehicle;
            let price = crate::convert::cost(m);
            let mut v = Vec::new();
            if !vehicle || may {
                v.push(("mech", "'Mech", if vehicle { price } else { 0 }, !vehicle));
            }
            if vehicle || may {
                v.push(("vehicle", "Vehicle", if vehicle { 0 } else { price }, vehicle));
            }
            return if v.len() > 1 { v } else { Vec::new() };
        }
        let air = s.form == Form::Air;
        let mut v = Vec::new();
        if !air || may {
            v.push(("mech", "'Mech", 0, !air));
        }
        if air {
            v.push(("air", "Fly", 0, true));
            if crate::airmech::aloft(m).is_none() {
                v.push(("walk", "On its legs", 0, false));
            }
        } else if may {
            v.push(("air", "AirMech", 0, false));
        }
        return if v.len() > 1 { v } else { Vec::new() };
    }
    if let Some(d) = m.infantry().filter(|d| d.walk > 0) {
        if let Some(c) = d.craft.filter(|c| c.water) {
            let beside = |want: bool| (0..6).filter_map(|k| crate::movement_attacks::neighbour(m.hex.as_deref().unwrap(), k)).any(|n| b.board.hexes.get(&n).is_some_and(|h| (h.depth.unwrap_or(0) >= 1) == want && !h.impassable));
            let afloat = c.at.is_some();
            if afloat && c.at == Some(0) && beside(false) || !afloat && beside(true) {
                return vec![("shore", "On foot", 0, !afloat), ("swim", "Swim", 0, afloat)];
            }
        }
    }
    Vec::new()
}

/// Makes the choices true on the unit, which has just begun its move (`convert::choose`): what they do to its MP and its ways to go. The lines that go in
/// the log when the move is committed.
pub fn apply(b: &mut Battle, u: UnitId) -> Vec<String> {
    let offered = offer(b, u);
    if let Some(n) = b.units[u].side_name.clone().filter(|_| person(b, u)) {
        b.player.unit_mut(&n).types_offer = offered;
    }
    let c = choice(b, u);
    let mut said = Vec::new();
    if c == TypeChoice::default() || b.units[u].hex.is_none() {
        return said;
    }
    if let Some(id) = c.form.as_deref().filter(|id| forms(b, u).iter().any(|f| f.0 == *id && !f.3)) {
        match id {
            "mech" | "vehicle" => said.extend(if b.units[u].shift.as_ref().is_some_and(|s| s.wing.is_some()) { crate::airmech::change_now(b, u) } else { crate::convert::change_now(b, u) }),
            "air" => said.extend(crate::airmech::change_now(b, u)),
            "walk" => crate::airmech::stay_on_legs(b, u),
            _ => {
                if let Some(x) = b.units[u].infantry_mut().and_then(|d| d.craft.as_mut()) {
                    x.on = id == "swim";
                }
            }
        }
    }
    if let Some(l) = c.level.filter(|l| levels(b, u).is_some_and(|x| x.2.iter().any(|y| y.0 == *l))) {
        set_level(&mut b.units[u], l);
    }
    if c.shake && crate::anti_mech::may_shake(b, u) {
        b.units[u].vehicle_mut().unwrap().erratic = true;
        said.push(format!("  [Movement] {} drives erratically to shake off the infantry: Cruising MP, counted as flank speed (TW p.222).", b.units[u].name_of()));
    }
    said
}

fn set_level(m: &mut Mech, l: i64) {
    if let Some(v) = m.vehicle_mut() {
        if let Some(d) = v.dive.as_mut() {
            d.plan = -l;
        } else if let Some(f) = v.flight.as_mut() {
            f.change = Some(l).filter(|l| *l != f.at.unwrap_or(f.ground));
        }
    } else if let Some(c) = m.infantry_mut().and_then(|d| d.craft.as_mut()) {
        c.plan = if c.water { -l } else { l };
    }
}

/// The MP the chosen change of level costs.
pub fn climb(b: &Battle, u: UnitId) -> i64 {
    let c = choice(b, u);
    c.level.and_then(|l| levels(b, u)?.2.into_iter().find(|x| x.0 == l)).map_or(0, |x| x.1)
}

/// A VTOL's landing at the end of a move to `hex` that costs `spent` MP in `mode`: Ok(the MP of coming down), or why not (TW p.54).
pub fn landing(b: &Battle, u: UnitId, hex: &str, mode: &str, spent: i64) -> Result<i64, String> {
    let m = &b.units[u];
    let v = m.vehicle().filter(|v| v.motive.rotor()).ok_or("only a VTOL lands this way")?;
    let f = v.flight.ok_or("it does not fly")?;
    let level = f.change.or(f.at).ok_or("it is on the ground")?;
    let info = b.board.hexes.get(hex).ok_or("where?")?;
    if !crate::flight::may_land_on(info, v.motive, v.chassis) {
        return Err(format!("it cannot land at {}", hex));
    }
    if (0..b.units.len()).any(|o| o != u && !b.units[o].destroyed && b.units[o].hex.as_deref() == Some(hex)) {
        return Err(format!("another unit stands at {}", hex));
    }
    let down = level - info.surface_level.unwrap_or(info.level);
    let purse = if mode == "Walk" { compute_walk_mp(m) } else { compute_running_mp(m) };
    if spent + down > purse {
        return Err(format!("landing at {} takes {} MP more, and it has {} left{}", hex, down, (purse - spent).max(0), if mode == "Walk" { " at Cruise" } else { "" }));
    }
    Ok(down)
}

/// What the person may choose for the unit's next move, and what is chosen: null when there is nothing (every battle of 'Mechs alone).
fn offer(b: &Battle, u: UnitId) -> Value {
    if !concerns(b, u) || !person(b, u) || b.units[u].hex.is_none() {
        return Value::Null;
    }
    let (c, m) = (choice(b, u), &b.units[u]);
    let mut o = serde_json::Map::new();
    if !is_immobile(m) {
        if let Some((now, word, list)) = levels(b, u).filter(|x| x.2.len() > 1) {
            let plan = c.level.filter(|l| list.iter().any(|x| x.0 == *l)).unwrap_or(now);
            o.insert("level".into(), json!({"word": word, "now": now, "plan": plan, "list": list}));
        }
        if m.vehicle().is_some_and(|v| v.motive.rotor() && v.flight.is_some_and(|f| f.at.or(f.change).is_some())) {
            o.insert("land".into(), json!(c.land));
        }
        let f = forms(b, u);
        if !f.is_empty() {
            let want = c.form.as_deref().filter(|id| f.iter().any(|x| x.0 == *id));
            o.insert("forms".into(), json!(f.iter().map(|x| json!({"id": x.0, "label": x.1, "mp": x.2, "now": x.3, "on": want.map_or(x.3, |w| w == x.0)})).collect::<Vec<_>>()));
        }
        let floors = crate::hybrid_buildings::on_offer(b, u);
        if !floors.is_null() {
            o.insert("floors".into(), floors);
        }
        if crate::anti_mech::may_shake(b, u) {
            o.insert("shake".into(), json!(c.shake));
        }
    }
    if !crate::hex_share::mechs_only(b) {
        let name = |x: UnitId| b.units[x].side_name.clone().unwrap_or_default();
        let aboard: Vec<Value> = crate::carriers::load(b, u).into_iter().map(|x| json!({"id": x, "name": name(x), "on": c.unload == Some(x)})).collect();
        if !aboard.is_empty() {
            o.insert("aboard".into(), json!(aboard));
        }
        let near = compute_running_mp(m).max(m.base_jump_mp) + 1;
        let waiting: Vec<Value> = (0..b.units.len())
            .filter(|&x| !b.units[x].moved_this_turn && b.units[x].hex.is_some() && crate::carriers::room(b, x, u).is_some() && crate::forces::distance(b, x, u).is_some_and(|d| d <= near))
            .map(|x| json!({"id": x, "name": name(x), "hex": b.units[x].hex, "on": c.board.contains(&x)}))
            .collect();
        if !waiting.is_empty() {
            o.insert("waiting".into(), json!(waiting));
        }
    }
    if o.is_empty() { Value::Null } else { Value::Object(o) }
}

/// What `apply` last found on offer for this unit.
pub fn offered(b: &Battle, u: UnitId) -> Value {
    if !concerns(b, u) {
        return Value::Null;
    }
    b.units[u].side_name.as_ref().and_then(|n| b.player.unit(n)).map_or(Value::Null, |c| c.types_offer.clone())
}

/// The page's choice: only what `v` names changes.
pub fn set(b: &mut Battle, u: UnitId, v: &Value) {
    let side = b.units[u].side_name.clone().unwrap_or_default();
    let t = &mut b.player.unit_mut(&side).types;
    let id = |x: &Value| x.as_u64().map(|x| x as UnitId);
    if let Some(l) = v.get("level") {
        t.level = l.as_i64();
    }
    if let Some(l) = v.get("land").and_then(|x| x.as_bool()) {
        t.land = l;
    }
    if let Some(f) = v.get("form") {
        // another form has other levels
        (t.form, t.level) = (f.as_str().map(String::from), None);
    }
    if let Some(s) = v.get("shake").and_then(|x| x.as_bool()) {
        t.shake = s;
    }
    if let Some(x) = v.get("unload") {
        t.unload = id(x);
    }
    if let Some(x) = v.get("board").and_then(|x| x.as_array()) {
        t.board = x.iter().filter_map(id).collect();
    }
}

/// The floor a person's infantry or ProtoMech goes to at the end of its move.
pub fn floor(b: &Battle, u: UnitId) -> Option<i64> {
    choice(b, u).floor
}

/// "floor" in the answer to a movement question: checked against the move it comes with, and kept for the end of it.
pub fn set_floor(b: &mut Battle, u: UnitId, want: Option<i64>, hex: &str, mode: &str, spent: i64) -> Result<(), String> {
    if let Some(f) = want {
        if !crate::hybrid_buildings::floors(b, u, hex, mode, spent).is_some_and(|x| x.1.iter().any(|y| y.0 == f)) {
            return Err(format!("it cannot get to floor {} there with the MP it has left", f));
        }
    }
    let side = b.units[u].side_name.clone().unwrap_or_default();
    b.player.unit_mut(&side).types.floor = want;
    Ok(())
}

/// Does it mean to land?
pub fn lands(b: &Battle, u: UnitId) -> bool {
    choice(b, u).land
}

/// The one a person sends off the carrier: said in the log when it cannot.
pub fn unload(b: &mut Battle, carrier: UnitId, open: &[UnitId]) -> Option<UnitId> {
    let want = choice(b, carrier).unload?;
    if open.contains(&want) {
        return Some(want);
    }
    refused(b, want, "get off", carrier);
    None
}

pub fn board(b: &mut Battle, carrier: UnitId, open: &[crate::carriers::Berth]) -> Vec<UnitId> {
    let (yes, no): (Vec<UnitId>, Vec<UnitId>) = choice(b, carrier).board.into_iter().partition(|w| open.iter().any(|o| o.unit == *w));
    for w in no {
        refused(b, w, "get on", carrier);
    }
    yes
}

fn refused(b: &mut Battle, who: UnitId, what: &str, carrier: UnitId) {
    if who < b.units.len() {
        let line = format!("  [Movement] {} cannot {} {} here.", b.units[who].name_of(), what, b.units[carrier].name_of());
        b.log(line);
    }
}

/// The move is over: the next one starts without choices.
pub fn done(b: &mut Battle, u: UnitId) {
    if person(b, u) {
        let side = b.units[u].side_name.clone().unwrap_or_default();
        b.player.unit_mut(&side).types = TypeChoice::default();
    }
}
