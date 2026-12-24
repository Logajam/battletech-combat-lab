//! What KIND of unit this is, and the questions the rest of the engine asks about it (spec G1, INTEGRATION__UNIT_TYPES_SPEC_1.md).
//!
//! One rule holds this file together: the engine asks a QUESTION here ("does it track heat?"), never "is it a vehicle?" where the answer is
//! needed. Every `match` on `UnitKind` names every kind, with no catch-all arm, so the next kind added does not compile until each question has
//! an answer for it. A BattleMech carries no extra data (`Mech::kind_data` is None), so 'Mech battles, saves and speed stay as they were.

use serde_json::{json, Map, Value};

use crate::equipment::ItemId;
use crate::mech_state::Mech;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum UnitKind {
    BattleMech,
    Vehicle,
    /// a conventional platoon or a squad of battle armor (infantry.rs)
    Infantry,
    /// (proto.rs)
    Proto,
}

/// How a vehicle moves (TW p.20; the `.blk` file's motion_type).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Motive {
    Tracked,
    Wheeled,
    Hover,
    /// rotor craft (TW pp.54, 196-198); `VehicleData::flight` says how high it is
    Vtol,
    /// wing-in-ground-effect craft (TW pp.55-56, 199): a ground vehicle's tables, one level up while it keeps moving
    Wige,
    /// ships (TW pp.56, 198): water of Depth 1 or more only, on the surface
    Naval,
    Hydrofoil,
    /// the same, and it may dive: not built, it fights on the surface
    Submarine,
}

impl Motive {
    pub fn name(&self) -> &'static str {
        match self {
            Motive::Tracked => "tracked",
            Motive::Wheeled => "wheeled",
            Motive::Hover => "hover",
            Motive::Vtol => "VTOL",
            Motive::Wige => "WiGE",
            Motive::Naval => "naval",
            Motive::Hydrofoil => "hydrofoil",
            Motive::Submarine => "submarine",
        }
    }
    pub fn from_name(n: &str) -> Option<Motive> {
        match n.trim().to_lowercase().as_str() {
            "tracked" => Some(Motive::Tracked),
            "wheeled" => Some(Motive::Wheeled),
            "hover" => Some(Motive::Hover),
            "vtol" => Some(Motive::Vtol),
            "wige" => Some(Motive::Wige),
            "naval" => Some(Motive::Naval),
            "hydrofoil" => Some(Motive::Hydrofoil),
            "submarine" => Some(Motive::Submarine),
            _ => None,
        }
    }
    /// The type modifier of the Battle Value (TM p.316).
    pub fn bv_modifier(&self) -> f64 {
        match self {
            Motive::Tracked => 0.9,
            Motive::Wheeled => 0.8,
            Motive::Hover => 0.7,
            Motive::Vtol | Motive::Wige => 0.7,
            Motive::Naval | Motive::Hydrofoil | Motive::Submarine => 0.6,
        }
    }
    /// Does it move through the air?
    pub fn flies(&self) -> bool {
        match self {
            Motive::Tracked | Motive::Wheeled | Motive::Hover => false,
            Motive::Naval | Motive::Hydrofoil | Motive::Submarine => false,
            Motive::Vtol | Motive::Wige => true,
        }
    }
    /// Does it fly on a rotor: any height it likes, the VTOL hit and critical tables (TW pp.196-198)?
    pub fn rotor(&self) -> bool {
        match self {
            Motive::Tracked | Motive::Wheeled | Motive::Hover | Motive::Wige => false,
            Motive::Naval | Motive::Hydrofoil | Motive::Submarine => false,
            Motive::Vtol => true,
        }
    }
    /// Is it a ship: on water of Depth 1 or more, and nowhere else (TW p.56)?
    pub fn ship(&self) -> bool {
        match self {
            Motive::Tracked | Motive::Wheeled | Motive::Hover | Motive::Vtol | Motive::Wige => false,
            Motive::Naval | Motive::Hydrofoil | Motive::Submarine => true,
        }
    }
    /// Added to a roll on the Motive System Damage Table (TW p.193).
    pub fn motive_damage_modifier(&self) -> i64 {
        match self {
            Motive::Tracked | Motive::Naval | Motive::Submarine => 0,
            Motive::Wheeled => 2,
            Motive::Hover | Motive::Hydrofoil => 3,
            Motive::Wige => 4,
            Motive::Vtol => 0, // it has no motive table: its rotor takes the damage (TW p.197)
        }
    }
    /// The modifier in place of `motive_damage_modifier` for the roll when a jump ends (TO:AUE p.161).
    pub fn jump_landing_modifier(&self) -> i64 {
        match self {
            Motive::Tracked => 2,
            Motive::Wheeled => 1,
            Motive::Hover => -1,
            Motive::Vtol | Motive::Wige | Motive::Naval | Motive::Hydrofoil | Motive::Submarine => 0,
        }
    }
    /// Does it set off a minefield it enters (Core p.156: hovercraft and VTOLs never do)?
    pub fn sets_off_mines(&self) -> bool {
        match self {
            Motive::Tracked | Motive::Wheeled => true,
            Motive::Hover | Motive::Vtol | Motive::Wige | Motive::Naval | Motive::Hydrofoil | Motive::Submarine => false,
        }
    }
    /// Where a turn at Flank speed can carry it off its line: tracks and wheels skid on pavement (TW p.62), a hovercraft or a VTOL sideslips anywhere (p.67).
    pub fn slides(&self) -> Slide {
        match self {
            Motive::Tracked | Motive::Wheeled => Slide::Skid,
            Motive::Hover | Motive::Vtol | Motive::Wige => Slide::Sideslip,
            Motive::Naval | Motive::Hydrofoil | Motive::Submarine => Slide::None,
        }
    }
}

/// What a turn at Flank speed risks (`Motive::slides`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Slide {
    None,
    Skid,
    Sideslip,
}

/// Chassis changes that change what ground a vehicle may cross, or its price (TW p.52 notes; the dune buggy, flotation hull and amphibious chassis of
/// Combat Vehicles are not in the rules library: MegaMek).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Chassis {
    /// may cross water of any depth on the surface, 2 MP a hex, at Cruise
    pub floats: bool,
    /// a wheeled support vehicle without the off-road chassis: 1 more MP a hex
    pub road_bound: bool,
    /// monocycle or bicycle: may enter light woods
    pub cycle: bool,
    /// no extra MP for sand; its -1 Cruising MP is in the unit's own figure
    pub dune_buggy: bool,
    /// no extra MP for snow
    pub snowmobile: bool,
    /// it can skid on pavement: the `SKIDDING` setting, laid on every vehicle when a battle starts (`vehicle_move::ready`)
    pub skids: bool,
    /// it goes through water along the bottom at a 'Mech's price: a QuadVee in Vehicle mode (convert.rs)
    pub wades: bool,
}

/// One turret: where it points (hexsides clockwise from the hull's facing) and what is wrong with it (TW p.195).
#[derive(Clone, Debug, PartialEq)]
pub struct TurretState {
    pub location: String,
    /// the hexside it points at, clockwise from the hull's facing (`arcs::declare`)
    pub pointing: i64,
    pub jammed: bool,
    /// it has jammed before: the next jam, cleared or not, locks it for good (TW p.195)
    pub has_jammed: bool,
    pub locked: bool,
}

/// Where a flying vehicle is (`crate::flight`). All levels are absolute, counted as the map counts its hexes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flight {
    /// the elevation it flies at; None: it has landed. A WiGE's is 1 above the hex it is in: `flight::follow` keeps it so when it moves
    pub at: Option<i64>,
    /// the elevation it means to fly at (`flight::ready` sets it when the battle starts); None: not in a battle yet
    pub plan: Option<i64>,
    /// the level of the ground it stands on when landed
    pub ground: i64,
    /// a co-pilot hit: +1 to every to-hit roll (TW p.197). The pilot's hit is `VehicleData::driver_hit`.
    pub co_pilot_hit: bool,
    /// flight stabilizer hit: Cruise at most, +3 to Driving Skill Rolls, +1 to hit (TW p.198)
    pub stabilizer_hit: bool,
    /// a VTOL jet booster (TO:AUE p.162): Flank is twice Cruise, for +3 on the rolls against a sideslip of a move that needs it
    pub jet_booster: bool,
    /// this turn's move does (`flight::start_move`)
    pub boosting: bool,
    /// a WiGE only: the hexes this turn's move already has behind it (`flight::go_on`), and whether it took off this turn. In the air it needs five a turn
    /// or it lands (TW p.55), except on the turn it took off.
    pub flown: i64,
    pub took_off: bool,
    /// the turn it crashed in and lived: no attacks (TW p.68)
    pub crashed_turn: Option<i64>,
    /// a person's VTOL: the elevation it changes to before it moves on (`types_choice`); only while it is choosing and starting its move
    pub change: Option<i64>,
}

/// What only a vehicle has. The damage fields all start empty.
#[derive(Clone, Debug, PartialEq)]
pub struct VehicleData {
    pub motive: Motive,
    /// a support vehicle (TW pp.204-207), with its Barrier Armor Rating when the file gives one
    pub support: bool,
    pub barrier: Option<i64>,
    /// to-hit modifier of its fire control (TW p.206): 0 for a Combat Vehicle or advanced, +1 basic, +2 none
    pub fire_control: i64,
    /// chassis changes: armored (TW p.207), and those that matter to its movement
    pub armored_chassis: bool,
    pub chassis: Chassis,
    /// environmentally sealed chassis (TM p.122 for support vehicles; a few combat vehicles have it)
    pub sealed: bool,
    pub omni: bool,
    pub trailer: bool,
    /// what it pulls, or what pulls it (`tow`)
    pub tow: crate::tow::Tow,
    /// over its motive type's usual weight limit: a large support vehicle (TW p.206) or a superheavy combat vehicle (TO:AUE p.190), two levels tall
    pub large: bool,
    /// tons of room for infantry (used once infantry exists)
    pub troop_space: f64,
    /// is infantry inside it (`carriers`)?
    pub loaded: bool,
    /// its exact weight in tons (`Mech::mass` is whole tons, rounded up)
    pub tons: f64,
    /// weapons on a sponson or a pintle (TO:AUE p.160): they cover the whole side, front to rear
    pub sponsons: Vec<ItemId>,
    /// infantry weapons on a small support vehicle (`infantry::small_arm`)
    pub small_arms: Vec<crate::infantry::Gun>,
    pub turrets: Vec<TurretState>,
    // ---- damage ----
    /// Cruising MP now: motive damage lowers it for good (TW p.193). `Mech::base_walk_mp` keeps the undamaged figure.
    pub cruise_mp: i64,
    /// which rows of the motive table have been rolled: each adds its Driving Skill modifier once (+1, +2, +3)
    pub motive_minor: bool,
    pub motive_moderate: bool,
    pub motive_heavy: bool,
    /// the table's last row: no movement for the rest of the game, and an immobile target
    pub motive_gone: bool,
    /// rows rolled this phase that take effect when it ends: 1 minor, 2 moderate, 3 heavy, 4 major
    pub motive_pending: Vec<i64>,
    pub driver_hit: bool,
    pub commander_hit: bool,
    pub crew_killed: bool,
    /// the last turn the crew is stunned through (TW pp.194-195)
    pub stunned_through: Option<i64>,
    /// the turn it was stunned on: the effect starts the turn after
    pub stunned_since: Option<i64>,
    /// it drives erratically this move to shake off a swarm: Cruising MP, counted as flank speed (TW p.222)
    pub erratic: bool,
    pub engine_hit: bool,
    pub sensor_hits: i64,
    /// locations whose stabilizer is hit: their weapons double the attacker movement modifier
    pub stabilizers: Vec<String>,
    /// weapons that cannot fire until the crew clears them
    pub malfunctions: Vec<ItemId>,
    /// the turn whose Weapon Attack Phase the crew spends clearing a jammed turret or a malfunction instead of firing (TW pp.195-196)
    pub clearing: Option<i64>,
    /// the turn it last skidded in (TW p.62)
    pub skidded_turn: Option<i64>,
    /// a critical hit that destroyed the whole vehicle (its name, for the log and the results)
    pub wrecked_by: Option<String>,
    /// rotor craft only
    pub flight: Option<Flight>,
    /// submarines only: how deep it is (`dive`)
    pub dive: Option<crate::dive::Dive>,
}

impl VehicleData {
    pub fn new(motive: Motive, cruise_mp: i64) -> VehicleData {
        VehicleData {
            motive,
            support: false,
            barrier: None,
            fire_control: 0,
            armored_chassis: false,
            chassis: Chassis::default(),
            sealed: false,
            omni: false,
            trailer: false,
            tow: Default::default(),
            large: false,
            troop_space: 0.0,
            loaded: false,
            tons: 0.0,
            sponsons: Vec::new(),
            small_arms: Vec::new(),
            turrets: Vec::new(),
            cruise_mp,
            motive_minor: false,
            motive_moderate: false,
            motive_heavy: false,
            motive_gone: false,
            motive_pending: Vec::new(),
            driver_hit: false,
            commander_hit: false,
            crew_killed: false,
            stunned_through: None,
            stunned_since: None,
            erratic: false,
            engine_hit: false,
            sensor_hits: 0,
            stabilizers: Vec::new(),
            malfunctions: Vec::new(),
            clearing: None,
            skidded_turn: None,
            wrecked_by: None,
            flight: if motive.flies() { Some(Flight::default()) } else { None },
            dive: (motive == Motive::Submarine).then(Default::default),
        }
    }

    /// Six armored sides, not four (TW p.206; TO:AUE p.190). A large VTOL keeps the usual ones.
    pub fn six_sided(&self) -> bool {
        self.large && !self.motive.rotor()
    }

    /// A large SUPPORT vehicle: it fills its hex, is easier to hit and fires at many targets (TW pp.57, 110, 206). A superheavy combat vehicle does not.
    pub fn large_support(&self) -> bool {
        self.large && self.support
    }

    /// The Driving Skill Roll modifier from damage: each motive row once, at most +6 in all (TW p.193), the driver +2, the commander +1 (TW pp.194-195).
    pub fn driving_modifier(&self) -> i64 {
        let motive = i64::from(self.motive_minor) + 2 * i64::from(self.motive_moderate) + 3 * i64::from(self.motive_heavy);
        motive.min(6) + 2 * i64::from(self.driver_hit) + i64::from(self.commander_hit) + if self.flight.is_some_and(|f| f.stabilizer_hit) { 3 } else { 0 }
    }

    /// The elevation it flies at, None on the ground.
    #[inline]
    pub fn airborne(&self) -> Option<i64> {
        self.flight.and_then(|f| f.at)
    }

    /// Is the crew stunned on `turn`: Cruise at most, no attacks (TW p.195)?
    pub fn stunned(&self, turn: i64) -> bool {
        self.stunned_since.is_some_and(|t| turn > t) && self.stunned_through.is_some_and(|t| turn <= t)
    }

    pub fn turret(&self, location: &str) -> Option<&TurretState> {
        self.turrets.iter().find(|t| t.location == location)
    }

    /// `addr` gives an item's address: a save names items by it, never by number.
    pub fn to_json(&self, addr: &dyn Fn(ItemId) -> String) -> Value {
        let mut m = Map::new();
        m.insert("kind".into(), json!("vehicle"));
        m.insert("motive".into(), json!(self.motive.name()));
        m.insert("support".into(), json!(self.support));
        m.insert("barrier".into(), json!(self.barrier));
        m.insert("fire_control".into(), json!(self.fire_control));
        m.insert("armored_chassis".into(), json!(self.armored_chassis));
        let c = &self.chassis;
        m.insert("chassis".into(), json!({"floats": c.floats, "road_bound": c.road_bound, "cycle": c.cycle, "dune_buggy": c.dune_buggy, "snowmobile": c.snowmobile, "skids": c.skids}));
        m.insert("sealed".into(), json!(self.sealed));
        m.insert("omni".into(), json!(self.omni));
        m.insert("trailer".into(), json!(self.trailer));
        if self.tow != crate::tow::Tow::default() {
            m.insert("tow".into(), self.tow.to_json());
        }
        if self.large {
            m.insert("large".into(), json!(true));
        }
        m.insert("troop_space".into(), json!(self.troop_space));
        m.insert("loaded".into(), json!(self.loaded));
        m.insert("tons".into(), json!(self.tons));
        m.insert("sponsons".into(), json!(self.sponsons.iter().map(|i| addr(*i)).collect::<Vec<_>>()));
        if !self.small_arms.is_empty() {
            m.insert("small_arms".into(), json!(self.small_arms.iter().map(|g| g.to_json(addr)).collect::<Vec<_>>()));
        }
        m.insert(
            "turrets".into(),
            Value::Array(self.turrets.iter().map(|t| json!({"location": t.location, "pointing": t.pointing, "jammed": t.jammed, "has_jammed": t.has_jammed, "locked": t.locked})).collect()),
        );
        m.insert("cruise_mp".into(), json!(self.cruise_mp));
        m.insert("motive_minor".into(), json!(self.motive_minor));
        m.insert("motive_moderate".into(), json!(self.motive_moderate));
        m.insert("motive_heavy".into(), json!(self.motive_heavy));
        m.insert("motive_gone".into(), json!(self.motive_gone));
        m.insert("motive_pending".into(), json!(self.motive_pending));
        m.insert("driver_hit".into(), json!(self.driver_hit));
        m.insert("commander_hit".into(), json!(self.commander_hit));
        m.insert("crew_killed".into(), json!(self.crew_killed));
        m.insert("stunned_through".into(), json!(self.stunned_through));
        m.insert("stunned_since".into(), json!(self.stunned_since));
        m.insert("erratic".into(), json!(self.erratic));
        m.insert("engine_hit".into(), json!(self.engine_hit));
        m.insert("sensor_hits".into(), json!(self.sensor_hits));
        m.insert("stabilizers".into(), json!(self.stabilizers));
        m.insert("malfunctions".into(), json!(self.malfunctions.iter().map(|i| addr(*i)).collect::<Vec<_>>()));
        m.insert("clearing".into(), json!(self.clearing));
        m.insert("skidded_turn".into(), json!(self.skidded_turn));
        m.insert("wrecked_by".into(), json!(self.wrecked_by));
        if let Some(d) = self.dive.filter(|d| *d != Default::default()) {
            m.insert("dive".into(), json!([d.at, d.plan]));
        }
        if let Some(f) = &self.flight {
            m.insert("flight".into(), json!({"at": f.at, "plan": f.plan, "ground": f.ground, "co_pilot_hit": f.co_pilot_hit, "stabilizer_hit": f.stabilizer_hit, "jet_booster": f.jet_booster, "boosting": f.boosting, "flown": f.flown, "took_off": f.took_off, "crashed_turn": f.crashed_turn}));
        }
        Value::Object(m)
    }

    /// Reads what `to_json` wrote; `item` finds an item by its address.
    pub fn from_json(v: &Value, item: &dyn Fn(&str) -> ItemId) -> VehicleData {
        let motive_name = v["motive"].as_str().unwrap_or("");
        let motive = Motive::from_name(motive_name).unwrap_or_else(|| panic!("a saved vehicle has an unknown motive type {:?}", motive_name));
        let flag = |k: &str| v[k].as_bool().unwrap_or(false);
        let items = |k: &str| v[k].as_array().into_iter().flatten().filter_map(|x| x.as_str()).map(item).collect::<Vec<_>>();
        VehicleData {
            motive,
            support: flag("support"),
            barrier: v["barrier"].as_i64(),
            fire_control: v["fire_control"].as_i64().unwrap_or(0),
            armored_chassis: flag("armored_chassis"),
            chassis: {
                let c = |k: &str| v["chassis"][k].as_bool().unwrap_or(false);
                Chassis { floats: c("floats"), road_bound: c("road_bound"), cycle: c("cycle"), dune_buggy: c("dune_buggy"), snowmobile: c("snowmobile"), skids: c("skids"), wades: false }
            },
            sealed: flag("sealed"),
            omni: flag("omni"),
            trailer: flag("trailer"),
            tow: crate::tow::Tow::from_json(&v["tow"]),
            large: flag("large"),
            troop_space: v["troop_space"].as_f64().unwrap_or(0.0),
            loaded: flag("loaded"),
            tons: v["tons"].as_f64().unwrap_or(0.0),
            sponsons: items("sponsons"),
            small_arms: v["small_arms"].as_array().into_iter().flatten().map(|g| crate::infantry::Gun::from_json(g, item)).collect(),
            turrets: v["turrets"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|t| TurretState {
                    location: t["location"].as_str().unwrap_or("Turret").to_string(),
                    pointing: t["pointing"].as_i64().unwrap_or(0),
                    jammed: t["jammed"].as_bool().unwrap_or(false),
                    has_jammed: t["has_jammed"].as_bool().unwrap_or(false),
                    locked: t["locked"].as_bool().unwrap_or(false),
                })
                .collect(),
            cruise_mp: v["cruise_mp"].as_i64().expect("a saved vehicle's cruise_mp"),
            motive_minor: flag("motive_minor"),
            motive_moderate: flag("motive_moderate"),
            motive_heavy: flag("motive_heavy"),
            motive_gone: flag("motive_gone"),
            motive_pending: v["motive_pending"].as_array().into_iter().flatten().filter_map(|x| x.as_i64()).collect(),
            driver_hit: flag("driver_hit"),
            commander_hit: flag("commander_hit"),
            crew_killed: flag("crew_killed"),
            stunned_through: v["stunned_through"].as_i64(),
            stunned_since: v["stunned_since"].as_i64(),
            erratic: flag("erratic"),
            engine_hit: flag("engine_hit"),
            sensor_hits: v["sensor_hits"].as_i64().unwrap_or(0),
            stabilizers: v["stabilizers"].as_array().into_iter().flatten().filter_map(|x| x.as_str()).map(|s| s.to_string()).collect(),
            malfunctions: items("malfunctions"),
            clearing: v["clearing"].as_i64(),
            skidded_turn: v["skidded_turn"].as_i64(),
            wrecked_by: v["wrecked_by"].as_str().map(|s| s.to_string()),
            dive: (motive == Motive::Submarine).then(|| crate::dive::Dive { at: v["dive"][0].as_i64().unwrap_or(0), plan: v["dive"][1].as_i64().unwrap_or(0) }),
            flight: if motive.flies() {
                let f = &v["flight"];
                let yes = |k: &str| f[k].as_bool().unwrap_or(false);
                Some(Flight { change: None, at: f["at"].as_i64(), plan: f["plan"].as_i64(), ground: f["ground"].as_i64().unwrap_or(0), co_pilot_hit: yes("co_pilot_hit"), stabilizer_hit: yes("stabilizer_hit"), jet_booster: yes("jet_booster"), boosting: yes("boosting"), flown: f["flown"].as_i64().unwrap_or(0), took_off: yes("took_off"), crashed_turn: f["crashed_turn"].as_i64() })
            } else {
                None
            },
        }
    }
}

/// What a unit that is not a BattleMech carries (`Mech::kind_data`; boxed, so a 'Mech pays for one empty pointer).
#[derive(Clone, Debug, PartialEq)]
pub enum KindData {
    Vehicle(VehicleData),
    Infantry(crate::infantry::InfantryData),
    Proto(crate::proto::ProtoData),
}

/// How far a unit's upper part turns on its own (TW pp.98-99).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Twist {
    None,
    /// a 'Mech's torso: `arcs::twist_offsets` has the details by body type
    Torso,
    /// a vehicle's turret: any hexside
    Turret,
}

/// One level tall and never "standing": the answer a prone 'Mech gives, so no partial cover either.
pub const VEHICLE_HEIGHT: crate::los::Height = crate::los::Height { levels: 1, standing: false, superheavy: false, rides: crate::los::Rides::Surface };
/// The same, on its feet: it walks under water, and one level of it covers a ProtoMech.
const PROTO_HEIGHT: crate::los::Height = crate::los::Height { rides: crate::los::Rides::Ground, ..VEHICLE_HEIGHT };

/// How a unit counts against the stacking limit (TW pp.57-58).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StackClass {
    /// one to a hex, whichever side it is on
    Mech,
    /// two a side with everything else
    Other,
}

impl Mech {
    #[inline]
    pub fn kind(&self) -> UnitKind {
        match self.kind_data.as_deref() {
            None => UnitKind::BattleMech,
            Some(KindData::Vehicle(_)) => UnitKind::Vehicle,
            Some(KindData::Infantry(_)) => UnitKind::Infantry,
            Some(KindData::Proto(_)) => UnitKind::Proto,
        }
    }
    #[inline]
    pub fn vehicle(&self) -> Option<&VehicleData> {
        match self.kind_data.as_deref() {
            Some(KindData::Vehicle(v)) => Some(v),
            Some(KindData::Infantry(_) | KindData::Proto(_)) | None => None,
        }
    }
    #[inline]
    pub fn vehicle_mut(&mut self) -> Option<&mut VehicleData> {
        match self.kind_data.as_deref_mut() {
            Some(KindData::Vehicle(v)) => Some(v),
            Some(KindData::Infantry(_) | KindData::Proto(_)) | None => None,
        }
    }

    #[inline]
    pub fn infantry(&self) -> Option<&crate::infantry::InfantryData> {
        match self.kind_data.as_deref() {
            Some(KindData::Infantry(v)) => Some(v),
            Some(KindData::Vehicle(_) | KindData::Proto(_)) | None => None,
        }
    }
    #[inline]
    pub fn infantry_mut(&mut self) -> Option<&mut crate::infantry::InfantryData> {
        match self.kind_data.as_deref_mut() {
            Some(KindData::Infantry(v)) => Some(v),
            Some(KindData::Vehicle(_) | KindData::Proto(_)) | None => None,
        }
    }
    /// The flight or swimming of a unit that has a second way of moving: flying and diving infantry (`craft`), and a glider ProtoMech.
    #[inline]
    pub fn craft(&self) -> Option<crate::craft::Craft> {
        self.infantry().map_or_else(|| self.proto()?.glider, |d| d.craft)
    }
    pub fn craft_mut(&mut self) -> Option<&mut crate::craft::Craft> {
        match self.kind_data.as_deref_mut() {
            Some(KindData::Infantry(d)) => d.craft.as_mut(),
            Some(KindData::Proto(d)) => d.glider.as_mut(),
            _ => None,
        }
    }
    #[inline]
    pub fn proto(&self) -> Option<&crate::proto::ProtoData> {
        match self.kind_data.as_deref() {
            Some(KindData::Proto(v)) => Some(v),
            Some(KindData::Vehicle(_) | KindData::Infantry(_)) | None => None,
        }
    }
    #[inline]
    pub fn proto_mut(&mut self) -> Option<&mut crate::proto::ProtoData> {
        match self.kind_data.as_deref_mut() {
            Some(KindData::Proto(v)) => Some(v),
            Some(KindData::Vehicle(_) | KindData::Infantry(_)) | None => None,
        }
    }
    /// A platoon of conventional infantry, whose losses are counted by TW pp.215-217?
    #[inline]
    pub fn is_platoon(&self) -> bool {
        self.infantry().is_some_and(|d| !d.suits)
    }
    /// A squad of battle armor?
    #[inline]
    pub fn is_suits(&self) -> bool {
        self.infantry().is_some_and(|d| d.suits)
    }

    /// The elevation it flies at; None for everything on the ground.
    #[inline]
    pub fn airborne(&self) -> Option<i64> {
        self.vehicle().and_then(|v| v.airborne()).or_else(|| self.craft()?.aloft()).or_else(|| crate::airmech::aloft(self))
    }

    /// What it counts as where units share a hex (hex_share.rs).
    pub fn class(&self) -> crate::hex_share::Class {
        match self.kind_data.as_deref() {
            None => crate::hex_share::Class::Mech,
            Some(KindData::Vehicle(_) | KindData::Proto(_)) => crate::hex_share::Class::Vehicle, // (TW p.184: a ProtoMech stacks as a vehicle)
            Some(KindData::Infantry(_)) => crate::hex_share::Class::Infantry,
        }
    }
    pub fn name_of(&self) -> String {
        self.side_name.clone().unwrap_or_default()
    }
    /// Is it up where nothing on the ground touches it: a VTOL in the air? A WiGE skims one level up and shares its hex with what stands there.
    #[inline]
    pub fn aloft(&self) -> bool {
        self.vehicle().is_some_and(|v| v.motive.rotor() && v.airborne().is_some()) || self.craft().is_some_and(|c| c.aloft().is_some())
    }

    /// Does it have a heat track (TW p.158: vehicles do not)?
    pub fn tracks_heat(&self) -> bool {
        match self.kind() {
            UnitKind::BattleMech => true,
            UnitKind::Vehicle | UnitKind::Infantry | UnitKind::Proto => false,
        }
    }
    /// Is it as low as a prone 'Mech to a physical attack: only a kick reaches it from its own level, only a punch from one below (TW p.144)?
    pub fn lies_low(&self) -> bool {
        self.prone || crate::convert::rolls(self) || crate::airmech::air(self) || self.kind_data.is_some() && !self.vehicle().is_some_and(|v| v.large)
    }
    /// Can it fall, lie prone and stand up?
    pub fn can_fall(&self) -> bool {
        match self.kind() {
            UnitKind::BattleMech => !crate::convert::rolls(self), // (IO p.133)
            UnitKind::Vehicle | UnitKind::Infantry | UnitKind::Proto => false,
        }
    }
    pub fn twist_kind(&self) -> Twist {
        match self.kind() {
            UnitKind::BattleMech | UnitKind::Proto => Twist::Torso,
            UnitKind::Infantry => Twist::None, // it fires all around (TW p.106)
            UnitKind::Vehicle => {
                if self.vehicle().is_some_and(|v| !v.turrets.is_empty()) {
                    Twist::Turret
                } else {
                    Twist::None
                }
            }
        }
    }
    /// Levels it stands above its hex (Core p.62 for 'Mechs; TW p.99: a vehicle is one level tall, a large one two).
    pub fn height(&self) -> crate::los::Height {
        match self.kind() {
            UnitKind::BattleMech if crate::convert::rolls(self) => crate::los::mech_height(true, false), // (IO p.134: one level tall, so the answer of one lying down: no partial cover, submerged at Depth 1)
            UnitKind::BattleMech if crate::airmech::air(self) => crate::airmech::height(self), // (IO p.112: one level tall, no partial cover)
            UnitKind::BattleMech => crate::los::mech_height(self.prone, crate::mech_state::is_superheavy(self)),
            UnitKind::Vehicle => {
                // (TW p.99; TO:AR counts superheavy combat vehicles with the large support vehicles)
                let body = crate::los::Height { levels: if self.vehicle().is_some_and(|v| v.large) { 2 } else { 1 }, ..VEHICLE_HEIGHT };
                match self.airborne() {
                    Some(_) if !self.aloft() => crate::los::Height { rides: crate::los::Rides::Skim, ..body },
                    Some(level) => crate::los::Height { rides: crate::los::Rides::Air(level), ..body },
                    None => {
                        let v = self.vehicle().unwrap();
                        let rides = match v.dive {
                            Some(d) if d.at > 0 => crate::los::Rides::Sunk(d.at),
                            _ if v.motive.ship() => crate::los::Rides::Afloat,
                            _ => body.rides,
                        };
                        crate::los::Height { rides, ..body }
                    }
                }
            }
            UnitKind::Infantry => match self.craft().and_then(|c| c.at.map(|at| (c.water, at))) {
                Some((false, level)) => crate::los::Height { rides: crate::los::Rides::Air(level), ..VEHICLE_HEIGHT },
                Some((true, 0)) => crate::los::Height { rides: crate::los::Rides::Afloat, ..VEHICLE_HEIGHT },
                Some((true, depth)) => crate::los::Height { rides: crate::los::Rides::Sunk(depth), ..VEHICLE_HEIGHT },
                None => crate::los::Height { rides: crate::hybrid_buildings::rides(self, VEHICLE_HEIGHT.rides), ..VEHICLE_HEIGHT },
            },
            // (a glider in the air is 1 level tall like any ProtoMech, IO p.99)
            UnitKind::Proto => crate::los::Height { rides: self.airborne().map_or_else(|| crate::hybrid_buildings::rides(self, PROTO_HEIGHT.rides), crate::los::Rides::Air), ..PROTO_HEIGHT },
        }
    }
    /// `height`, for a 'Mech that would stand or lie there (the bots look at places it is not in yet).
    pub fn height_when(&self, prone: bool) -> crate::los::Height {
        match self.kind() {
            UnitKind::BattleMech if crate::convert::rolls(self) || crate::airmech::air(self) => self.height(),
            UnitKind::BattleMech => crate::los::mech_height(prone, crate::mech_state::is_superheavy(self)),
            UnitKind::Vehicle | UnitKind::Infantry | UnitKind::Proto => self.height(),
        }
    }
    pub fn stack_class(&self) -> StackClass {
        match self.kind() {
            UnitKind::BattleMech => StackClass::Mech,
            UnitKind::Vehicle | UnitKind::Infantry | UnitKind::Proto => StackClass::Other,
        }
    }
    /// Punches, kicks, pushes, clubs (TW p.144: a vehicle may only charge, infantry makes no such attack at all).
    pub fn can_punch_kick(&self) -> bool {
        match self.kind() {
            UnitKind::BattleMech => !crate::convert::rolls(self) && !crate::airmech::flew(self), // (IO p.134: it may only charge; an AirMech's blows in the air, IO p.112, are on the backlog)
            UnitKind::Vehicle | UnitKind::Infantry | UnitKind::Proto => false,
        }
    }
    /// Piloting Skill Rolls for damage taken, and a MechWarrior who can be hurt or knocked out.
    pub fn has_pilot_rolls(&self) -> bool {
        match self.kind() {
            UnitKind::BattleMech => true,
            UnitKind::Vehicle | UnitKind::Infantry | UnitKind::Proto => false,
        }
    }
    /// May partial cover protect it (TW pp.102-103, 107: only a standing 'Mech; the owner, 2026-12-22, exception a)?
    pub fn can_have_partial_cover(&self) -> bool {
        match self.kind() {
            UnitKind::BattleMech => !crate::convert::rolls(self) && !crate::airmech::air(self),
            UnitKind::Vehicle | UnitKind::Infantry | UnitKind::Proto => false,
        }
    }
    /// Does damage left over at a destroyed location move to another one (TW p.128: only on a 'Mech)?
    pub fn damage_transfers(&self) -> bool {
        match self.kind() {
            UnitKind::BattleMech | UnitKind::Proto => true, // (a ProtoMech's to its torso, TW p.185)
            UnitKind::Vehicle | UnitKind::Infantry => false,
        }
    }
}

/// Could this unit's file be a vehicle's (`.blk`)? Asked of the TEXT, never of the file's name: a custom unit has none.
pub fn is_blk(text: &str) -> bool {
    text.contains("<UnitType>")
}

/// Reads a unit file of either format: the one door every place that loads units goes through.
pub fn parse_unit(db: &crate::equipment::EquipmentDb, text: &str, out: &mut String) -> Result<Mech, String> {
    if is_blk(text) {
        crate::blk_parser::parse_blk(db, text, out)
    } else {
        crate::mtf_parser::parse_mtf_any(db, text, out)
    }
}

/// May this unit play under the settings? `VEHICLES` off (the default) refuses every type but the 'Mech; true takes all that are built; a string names
/// the types it takes ("tracked, wheeled"), so that they can be released one at a time.
pub fn allowed(cfg: &crate::config::Config, m: &Mech) -> Result<(), String> {
    let Some(kind) = type_word(m) else { return Ok(()) };
    let setting = if cfg.has("VEHICLES") { cfg.get("VEHICLES").clone() } else { Value::Null };
    let on = match &setting {
        Value::Bool(b) => *b,
        Value::String(s) => s.split(',').any(|w| w.trim().eq_ignore_ascii_case(kind)),
        _ => false,
    };
    if on { Ok(()) } else { Err(format!("this is a {} unit, and only 'Mechs can play (the VEHICLES setting is off)", kind)) }
}

/// The type's word in the `VEHICLES` setting; None for a 'Mech.
pub fn type_word(m: &Mech) -> Option<&'static str> {
    match m.kind() {
        UnitKind::BattleMech => m.shift.as_ref().map(|s| if s.wing.is_some() { "lam" } else { "quadvee" }),
        UnitKind::Vehicle => Some(m.vehicle().unwrap().motive.name()),
        UnitKind::Infantry => Some(if m.is_suits() { "battle armor" } else { "infantry" }),
        UnitKind::Proto => Some("protomech"),
    }
}

/// A movement mode as this unit's players say it: a vehicle's Walk and Run are Cruise and Flank (TW p.48). Inside the engine both kinds use the first.
pub fn mode_word<'a>(m: &Mech, mode: &'a str) -> &'a str {
    if !crate::convert::driven(m) || m.proto().is_some() {
        return mode;
    }
    if m.infantry().is_some() {
        return if mode == "Stand Still" { "Stationary" } else if mode == "Jump" { mode } else { "Move" };
    }
    match mode {
        "Walk" => "Cruise",
        "Run" => "Flank",
        "Stand Still" => "Stationary",
        other => other,
    }
}

/// The damage still needed from `side` ("front", "left", "right", "rear") until a vehicle is gone: over its locations, the least of (armor +
/// structure) / (the share of hits from that side that land there), because losing ANY location ends it (TW p.193). Measured against the engine's own
/// damage code on 2026-12-22 (`examples/toughness.rs`): within a quarter of the median for tanks from 25 to 80 tons, from every side.
pub fn toughness(m: &Mech, side: &str) -> f64 {
    let v = m.vehicle().expect("a vehicle");
    let mut share: Vec<(&str, f64)> = Vec::with_capacity(6);
    for (loc, p) in crate::vehicle_tables::spread(v, side) {
        match share.iter_mut().find(|(n, _)| *n == loc) {
            Some(row) => row.1 += p,
            None => share.push((loc, p)),
        }
    }
    share.iter().map(|(l, p)| m.locations.get(*l).map_or(f64::INFINITY, |e| (e.armor.f() + e.structure.f()) / p)).fold(f64::INFINITY, f64::min)
}

/// What the bots' "life" (armor + weight x structure, all over) makes of a 'Mech beside the damage that really destroys it: 2.6 to 1, the average of
/// a Locust, a Hunchback and an Atlas (same measurement). A vehicle's life is priced in the same coin, or it would look 2.6 times too frail.
pub(crate) const LIFE_PER_DAMAGE: f64 = 2.6;
/// Its critical boxes and its pilot end a ProtoMech before its torso is shot away.
const PROTO_FRAILTY: f64 = 0.8;

/// What a unit that is no 'Mech has left to lose, in the bots' coin.
pub fn life(m: &Mech) -> f64 {
    if m.proto().is_some() {
        return LIFE_PER_DAMAGE * PROTO_FRAILTY * crate::proto::toughness(m);
    }
    if m.infantry().is_some() { crate::infantry_fire::life(m) } else { vehicle_life(m) }
}

/// A vehicle's life for the bots: its toughness, the average of the four sides, in the 'Mechs' coin.
pub fn vehicle_life(m: &Mech) -> f64 {
    LIFE_PER_DAMAGE * ["front", "left", "right", "rear"].iter().map(|s| toughness(m, s)).sum::<f64>() / 4.0
}
