//! Infantry with a second way of moving: battle armor, microlites and winged beasts that fly on VTOL MP (TW pp.54, 214; TO:AUE pp.106-108, 136), and suits
//! with UMUs, SCUBA platoons and sea beasts that swim as submarines do (TW p.56; TO:AUE pp.106, 153). Everything else about them is in `infantry`.
//!
//! STUBS for every bot (a person picks a level or depth: types_choice.rs): a flyer stays in the air the whole battle, at the level that clears the map (`flight::ready`); a
//! swimmer goes into the water when an enemy is in it and comes out when none is (`choose`).

use crate::battle::{Battle, UnitId};
use crate::board_parser::Hex;
use crate::infantry::InfantryData;
use crate::terrain_rules::{GroundLimit, Mover};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Craft {
    /// UMU or submarine MP; false: VTOL MP
    pub water: bool,
    pub mp: i64,
    /// this turn's move uses it; otherwise the unit walks
    pub on: bool,
    /// in the air: the elevation, as the map counts its hexes. In the water: levels under the surface, 0 afloat. None: on the ground
    pub at: Option<i64>,
    /// where its next move takes it
    pub plan: i64,
    /// turns it can stay under water (hipposaurs: 2; TO:AUE p.106), and how many it has been
    pub breath: Option<i64>,
    pub held: i64,
    /// a platoon's weapons reach half as far under water (TO:AUE p.153)
    pub half: bool,
}

impl Craft {
    pub fn new(water: bool, mp: i64) -> Craft {
        Craft { water, mp, on: !water, at: None, plan: 0, breath: None, held: 0, half: false }
    }
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!([self.water, self.mp, self.on, self.at, self.plan, self.breath, self.held, self.half])
    }
    pub fn from_json(v: &serde_json::Value) -> Option<Craft> {
        let a = v.as_array()?;
        let flag = |i: usize| a[i].as_bool().unwrap_or(false);
        Some(Craft { water: flag(0), mp: a[1].as_i64()?, on: flag(2), at: a[3].as_i64(), plan: a[4].as_i64().unwrap_or(0), breath: a[5].as_i64(), held: a[6].as_i64().unwrap_or(0), half: flag(7) })
    }
    /// The elevation it flies at.
    pub fn aloft(&self) -> Option<i64> {
        self.at.filter(|_| !self.water)
    }
    /// The depth it swims at.
    pub fn depth(&self) -> Option<i64> {
        self.at.filter(|_| self.water)
    }
}

fn wet(h: &Hex) -> bool {
    h.depth.unwrap_or(0) >= 1
}

/// How its next move goes, when it uses these MP.
pub fn ground_limit(d: &InfantryData) -> Option<GroundLimit> {
    let c = d.craft.filter(|c| c.on)?;
    let climb = c.at.map_or(0, |a| (a - c.plan).abs());
    let mover = if c.water { Mover::Diver { depth: c.plan, climb } } else { Mover::Flyer { level: c.plan, climb } };
    Some(GroundLimit { value: 1, mover, ..crate::terrain_rules::max_level_change(false, false) })
}

/// The ground under a unit that has just been placed or has come out of the water decides what it is doing there.
fn settle(b: &mut Battle, u: UnitId) {
    let Some(under) = b.units[u].hex.as_deref().and_then(|h| b.board.hexes.get(h)).map(wet) else { return };
    if let Some(c) = b.units[u].infantry_mut().and_then(|d| d.craft.as_mut()).filter(|c| c.water) {
        c.at = if under { Some(c.at.unwrap_or(0)) } else { None };
    }
}

/// The start of its move: which of its two ways of moving it uses, and at what depth.
pub fn choose(b: &mut Battle, u: UnitId) {
    settle(b, u);
    let Some(d) = b.units[u].infantry() else { return };
    let Some(c) = d.craft.filter(|c| c.water) else { return };
    let walks = d.walk > 0;
    let Some(hex) = b.units[u].hex.clone() else { return };
    let prey = crate::dive::prey(b, u);
    let beside = |b: &Battle, want: bool| (0..6).filter_map(|k| crate::movement_attacks::neighbour(&hex, k)).any(|n| b.board.hexes.get(&n).is_some_and(|h| wet(h) == want && !h.impassable));
    let (on, plan) = match c.at {
        // a person's stays as it is (`types_choice` changes it), but out of air it comes up
        at if crate::types_choice::person(b, u) => (at.is_some() || !walks, if c.breath.is_some_and(|n| c.held >= n) { 0 } else { at.unwrap_or(0) }),
        // on land: into the water beside it when an enemy is in there
        None => (!walks || prey && beside(b, true), 0),
        // afloat, nobody to fight here, and a shore beside it: ashore
        Some(0) if walks && !prey && beside(b, false) => (false, 0),
        Some(_) => (true, if c.breath.is_some_and(|n| c.held >= n) { 0 } else { crate::dive::stub_depth(b, u) }),
    };
    let c = b.units[u].infantry_mut().unwrap().craft.as_mut().unwrap();
    (c.on, c.plan) = (on, plan);
}

/// Its move has been chosen and costs `spent` MP: it goes up or down first.
pub fn start_move(b: &mut Battle, u: UnitId, spent: i64) {
    let Some(c) = b.units[u].infantry().and_then(|d| d.craft).filter(|c| c.water && c.on) else { return };
    let Some(at) = c.at.filter(|a| *a != c.plan && spent > 0) else { return };
    b.units[u].infantry_mut().unwrap().craft.as_mut().unwrap().at = Some(c.plan);
    let nm = b.units[u].name_of().to_string();
    let how = if c.plan == 0 { "surfaces".to_string() } else { format!("{} to Depth {}", if c.plan > at { "dives" } else { "rises" }, c.plan) };
    b.log(format!("  [Movement] {}: {} ({} MP; TW p.56).", nm, how, (c.plan - at).abs()));
}

/// Its move is over.
pub fn end_move(b: &mut Battle, u: UnitId) {
    if b.units[u].infantry().is_none_or(|d| d.craft.is_none()) || b.units[u].hex.is_none() {
        return;
    }
    let before = b.units[u].infantry().unwrap().craft.unwrap().at;
    settle(b, u);
    let c = b.units[u].infantry_mut().unwrap().craft.as_mut().unwrap();
    c.held = if c.depth().unwrap_or(0) > 0 { c.held + 1 } else { 0 };
    let word = match (c.water, before, c.at) {
        (true, None, Some(_)) => "goes into the water",
        (true, Some(_), None) => "comes ashore",
        _ => return,
    };
    let nm = b.units[u].name_of().to_string();
    b.log(format!("  [Movement] {} {}.", nm, word));
}
