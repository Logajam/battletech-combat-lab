//! Infantry (TW pp.212-229): conventional platoons and battle armor squads. What they are, how a `.blk` file becomes one, what they may walk on, and how
//! troopers are lost. How they shoot and are shot at is in `infantry_fire.rs`.
//!
//! A conventional platoon is ONE location, "Troopers": no armor, a point of structure for each trooper alive. A squad of battle armor has one location
//! a suit, "Trooper 1" on: its armor, and one point of structure for the soldier inside (TW p.219). Every weapon the unit fires as one attack is ONE
//! item in `crits["Squad"]`, and `InfantryData::guns` says how many troopers fire it and what each does. No 'Mech or vehicle table applies to it.

use std::sync::OnceLock;

use serde_json::{json, Map, Value};

use crate::battle::{Battle, UnitId};
use crate::blk_parser::{block, first, number};
use crate::board_parser::Hex;
use crate::equipment::{Equipment, ItemId, Slot, WeaponRange};
use crate::fasthash::{HashMap, IndexMap};
use crate::mech_state::{ArmorType, DamageType, Location, Mech, StructureType};
use crate::pyfmt::Num;
use crate::terrain_rules::{self, GroundLimit, Mover};
use crate::unit_kind::{KindData, Motive};

/// The one location of a conventional platoon, and where every infantry unit's weapons are.
pub const PLATOON: &str = "Troopers";
pub const SQUAD: &str = "Squad";

/// The most a platoon's own rifles can do a trooper (MegaMek: the 09/2021 errata).
const PRIMARY_CAP: f64 = 0.6;
/// The Anti-'Mech Skill of men not trained for it (TW p.40).
const UNTRAINED: i64 = 8;

/// What one attack of the unit is.
#[derive(Clone, Debug, PartialEq)]
pub enum Fire {
    /// a platoon's volley (or a squad's anti-personnel weapons): the cluster roll says how many troopers hit, `per` is each one's damage, `reach` the
    /// range class of the Conventional Infantry Range Modifier Table (TW p.215), `touch` the modifier into its own hex
    Volley { per: f64, reach: i64, touch: i64 },
    /// one battle armor weapon, carried by the suits listed: `each` damage a hit, `rack` missiles a launcher (0: no missile weapon)
    Suit { each: i64, rack: i64 },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Gun {
    pub item: ItemId,
    pub fire: Fire,
    /// the suits that carry it (numbers from 1); empty: every trooper
    pub carriers: Vec<usize>,
    /// its own to-hit modifier; `vsp`: a variable speed pulse laser's, by range bracket
    pub tn: i64,
    pub vsp: bool,
    /// what it does to conventional infantry: a class of the damage table of TW p.216 or the dice of p.217 ("direct", "missile", "h", "2"...)
    pub against: String,
    /// attacks left (missiles only: TW p.218); None: not counted
    pub shots: Option<i64>,
    /// mounted on an arm: the only weapons a swarm uses (TW p.223)
    pub on_arm: bool,
    /// a flame weapon (TW p.113)
    pub flame: bool,
    /// may only hurt conventional infantry (TW p.215, feature N)
    pub weak: bool,
    /// the troopers who fired it this turn (`infantry_fire::fire`)
    pub salvo: i64,
    /// what its launcher adds to its Cluster Hits rolls (Advanced SRMs +1: TW p.304; MRMs -1: Core p.186)
    pub spread: i64,
    pub special: Special,
    /// carried in a detachable weapon pack (TO:AUE p.99)
    pub pack: bool,
}

/// Battle armor weapons with a rule of their own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Special {
    #[default]
    None,
    /// an LB-X autocannon: four hits of 1 a suit, rolled like missiles; its whole damage in a swarm (TO:AUE p.98)
    Lbx,
    /// a man-portable plasma rifle: a hit burns infantry out like the big one (MegaMek)
    Plasma,
    /// a battle armor taser: one shot a suit, one suit a turn (TO:AUE p.158)
    Taser,
    /// a platoon's disposable weapons: every trooper's one shot, at three times the damage, in place of its own weapons (TO:AUE p.116)
    Once,
    /// battle armor pop-up mines: each trooper's mine under a 'Mech or vehicle in its own hex, in place of its other weapons (TW p.229)
    PopUp,
    /// a battle armor bomb rack: dropped on the hex the flying squad is over, one use (TW p.228)
    Bomb,
}

impl Special {
    /// Fired in place of every other weapon the unit has.
    pub fn alone(self) -> bool {
        matches!(self, Special::Once | Special::PopUp)
    }
}

const SPECIALS: [(Special, &str); 7] = [(Special::None, ""), (Special::Lbx, "lbx"), (Special::Plasma, "plasma"), (Special::Taser, "taser"), (Special::Once, "once"), (Special::PopUp, "popup"), (Special::Bomb, "bomb")];

/// Equipment that works by the rules every unit has for it (a light TAG, a compact Narc): an ordinary item, and the suits that carry it.
#[derive(Clone, Debug, PartialEq)]
pub struct Tool {
    pub item: ItemId,
    /// numbers from 1; empty: every trooper
    pub carriers: Vec<usize>,
    /// uses left; None: not counted
    pub shots: Option<i64>,
}

/// A field gun or a field artillery piece (TO:AUE p.123): an ordinary big weapon among the unit's items, and the troopers who serve it.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    pub item: ItemId,
    pub crew: i64,
    /// field artillery: it has a facing to turn, and its platoon crawls
    pub artillery: bool,
}

/// To-hit modifiers of hiding gear: by hexes moved this turn (0, 1, 2) against everybody, by range (short, medium, long) against all but conventional
/// infantry (TW pp.215, 228; TO:AUE p.130).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Hiding {
    pub still: [i64; 3],
    pub range: [i64; 3],
}

#[derive(Clone, Debug, PartialEq)]
pub struct InfantryData {
    /// battle armor; false: a conventional platoon
    pub suits: bool,
    /// a mechanized platoon's vehicles
    pub mechanized: Option<Motive>,
    /// motorized: the ground rules of men on foot
    pub motorized: bool,
    pub walk: i64,
    pub guns: Vec<Gun>,
    /// the field guns or the artillery piece it tows; `manned` says which still have their crew
    pub pieces: Vec<Piece>,
    /// where its field guns were turned to fire this turn (a hexside), until the End Phase
    pub gun_facing: Option<i64>,
    pub tools: Vec<Tool>,
    /// battle armor still carries its detachable weapon packs (TO:AUE p.99)
    pub packs: bool,
    /// a taser of its own shook it: +1 on its attacks through this turn (TO:AUE p.158)
    pub feedback: Option<i64>,
    /// troopers at full strength
    pub strength: i64,
    /// what the armor kit divides damage by (TO:AUE p.129)
    pub divisor: f64,
    /// a mechanized platoon's damaged trooper: a point of infantry damage it has already taken (TW p.217)
    pub dented: bool,
    pub hiding: Hiding,
    /// may make leg and swarm attacks (TW pp.220-221, 228), and is it trained and equipped for them (a platoon that is not has skill 8, TW p.40)
    pub anti_mech: bool,
    pub trained: bool,
    /// battle armor: fire resistant; the weight class (0 exoskeleton to 4 assault); vibro-claws a suit; magnetic claws
    pub fireproof: bool,
    pub weight: i64,
    pub vibro_claws: i64,
    pub magnets: bool,
    /// Inner Sphere suits with missile launchers on the body cannot jump while they carry them (TW p.214)
    pub burdened: bool,
    /// ... and those launchers' weapons, which the squad may jettison (`jettison`)
    pub drop: Vec<ItemId>,
    /// its Battle Value as built, before the skill factor (TM pp.314-317, as MegaMek's calculators read it)
    pub base_value: i64,
    /// the troopers this phase's attack has struck: each grouping strikes another one (TW p.219)
    pub struck: Vec<usize>,
    /// inferno missiles that hit it this turn (TW p.142)
    pub burning: i64,
    /// the unit it clings to, and the turn it caught hold (TW p.220; `anti_mech`)
    pub swarming: Option<(crate::battle::UnitId, i64)>,
    /// the unit it travels with (TW pp.223-228; `carriers`)
    pub aboard: Option<crate::carriers::Aboard>,
    /// battle armor that can ride on handholds, and with magnetic clamps on units without them (TW pp.226-227)
    pub rides: bool,
    pub clamps: bool,
    /// the turn it was thrown off, knocked down or got off its carrier: it does nothing more in it (TW pp.222, 224)
    pub thrown: Option<i64>,
    /// it flies or swims (`craft`)
    pub craft: Option<crate::craft::Craft>,
    /// what a beast-mounted platoon rides (TO:AUE pp.106-108)
    pub beast: Option<&'static Beast>,
    /// pain shunts: half the losses to fire, and no withdrawing over losses; sensory implants: 1 easier to hit with (IO pp.77-79)
    pub shunt: bool,
    pub sharp: bool,
    /// triple-strength implants: it hits harder in its own hex (IO p.81)
    pub myomer: bool,
    /// a battle armor Myomer Booster: every trooper adds to what a leg or swarm attack does (TO:AUE p.99)
    pub boosted: bool,
    /// its only jump is a Mechanical Jump Booster: no anti-'Mech attack in a turn it jumped (TO:AUE p.99)
    pub mech_jump: bool,
    /// a platoon's specialist gear and augmentations with a part in battle (`augment`): "sweeper", "pheromone", "toxin", "impaired", "suicide",
    /// "grapple", "claws", and "limbs:<damage a trooper>" for enhanced prosthetics
    pub gear: Vec<String>,
}

impl InfantryData {
    pub fn has(&self, what: &str) -> bool {
        self.gear.iter().any(|g| g == what)
    }
    /// what enhanced prosthetic weapons add for each trooper against a target in the platoon's own hex (IO p.84)
    pub fn limbs(&self) -> f64 {
        self.gear.iter().filter_map(|g| g.strip_prefix("limbs:")).filter_map(|n| n.parse::<f64>().ok()).sum()
    }
}

/// A riding beast (TO:AUE p.106).
#[derive(Debug, PartialEq)]
pub struct Beast {
    pub name: &'static str,
    /// 0 large, 1 very large, 2 monstrous: each step is one easier to hit
    pub size: i64,
    pub tons: f64,
    /// MP on the ground, in the air, in the water
    pub ground: i64,
    pub air: i64,
    pub sea: i64,
    /// what it adds in the platoon's own hex: dice against conventional infantry, points against anything else
    pub dice: i64,
    pub points: i64,
    pub divisor: f64,
    /// turns it can stay under water
    pub breath: Option<i64>,
}

#[rustfmt::skip]
static BEASTS: [Beast; 11] = [
    Beast { name: "Donkey",           size: 0, tons: 0.15, ground: 2, air: 0, sea: 0, dice: 0,  points: 0, divisor: 1.0, breath: None },
    Beast { name: "Coventry Kangaroo", size: 0, tons: 0.11, ground: 3, air: 0, sea: 0, dice: 1,  points: 1, divisor: 1.0, breath: None },
    Beast { name: "Horse",            size: 0, tons: 0.5,  ground: 3, air: 0, sea: 0, dice: 0,  points: 0, divisor: 1.0, breath: None },
    Beast { name: "Camel",            size: 0, tons: 0.65, ground: 2, air: 0, sea: 0, dice: 0,  points: 0, divisor: 1.0, breath: None },
    Beast { name: "Branth",           size: 0, tons: 0.72, ground: 0, air: 6, sea: 0, dice: 2,  points: 1, divisor: 1.0, breath: None },
    Beast { name: "Odessan Raxx",     size: 0, tons: 2.4,  ground: 2, air: 0, sea: 0, dice: 1,  points: 1, divisor: 1.0, breath: None },
    Beast { name: "Tabiranth",        size: 0, tons: 0.25, ground: 2, air: 0, sea: 0, dice: 1,  points: 1, divisor: 1.0, breath: None },
    Beast { name: "Tariq",            size: 0, tons: 0.51, ground: 5, air: 0, sea: 0, dice: 0,  points: 0, divisor: 1.0, breath: None },
    Beast { name: "Elephant",         size: 1, tons: 6.0,  ground: 2, air: 0, sea: 0, dice: 1,  points: 1, divisor: 2.0, breath: None },
    Beast { name: "Orca",             size: 1, tons: 7.2,  ground: 0, air: 0, sea: 5, dice: 2,  points: 1, divisor: 2.0, breath: Some(180) },
    Beast { name: "Hipposaur",        size: 2, tons: 35.5, ground: 1, air: 0, sea: 2, dice: 10, points: 4, divisor: 4.0, breath: Some(2) },
];

impl Gun {
    pub fn to_json(&self, addr: &dyn Fn(ItemId) -> String) -> Value {
        let mut m = Map::new();
        m.insert("item".into(), json!(addr(self.item)));
        match &self.fire {
            Fire::Volley { per, reach, touch } => m.insert("volley".into(), json!([per, reach, touch])),
            Fire::Suit { each, rack } => m.insert("suit".into(), json!([each, rack])),
        };
        m.insert("carriers".into(), json!(self.carriers));
        m.insert("tn".into(), json!(self.tn));
        m.insert("vsp".into(), json!(self.vsp));
        m.insert("against".into(), json!(self.against));
        m.insert("shots".into(), json!(self.shots));
        m.insert("on_arm".into(), json!(self.on_arm));
        m.insert("flame".into(), json!(self.flame));
        m.insert("weak".into(), json!(self.weak));
        m.insert("salvo".into(), json!(self.salvo));
        m.insert("spread".into(), json!(self.spread));
        m.insert("special".into(), json!(SPECIALS.iter().find(|s| s.0 == self.special).unwrap().1));
        m.insert("pack".into(), json!(self.pack));
        Value::Object(m)
    }
    pub fn from_json(g: &Value, item: &dyn Fn(&str) -> ItemId) -> Gun {
        let flag = |v: &Value, k: &str| v[k].as_bool().unwrap_or(false);
        let int = |v: &Value, k: &str| v[k].as_i64().unwrap_or_else(|| panic!("a saved infantry weapon has no {:?}", k));
        let list = |v: &Value| v.as_array().into_iter().flatten().filter_map(|x| x.as_u64()).map(|x| x as usize).collect::<Vec<_>>();
        Gun {
            item: item(g["item"].as_str().expect("a saved gun's item")),
            fire: match (g["volley"].as_array(), g["suit"].as_array()) {
                (Some(a), _) => Fire::Volley { per: a[0].as_f64().unwrap(), reach: a[1].as_i64().unwrap(), touch: a[2].as_i64().unwrap() },
                (_, Some(a)) => Fire::Suit { each: a[0].as_i64().unwrap(), rack: a[1].as_i64().unwrap() },
                _ => panic!("a saved infantry weapon of no kind"),
            },
            carriers: list(&g["carriers"]),
            tn: int(g, "tn"),
            vsp: flag(g, "vsp"),
            against: g["against"].as_str().unwrap_or("direct").to_string(),
            shots: g["shots"].as_i64(),
            on_arm: flag(g, "on_arm"),
            flame: flag(g, "flame"),
            weak: flag(g, "weak"),
            salvo: g["salvo"].as_i64().unwrap_or(0),
            spread: g["spread"].as_i64().unwrap_or(0),
            special: SPECIALS.iter().find(|s| g["special"].as_str() == Some(s.1)).map_or(Special::None, |s| s.0),
            pack: flag(g, "pack"),
        }
    }
}

impl InfantryData {
    pub fn gun(&self, w: ItemId) -> Option<&Gun> {
        self.guns.iter().find(|g| g.item == w)
    }
    pub fn to_json(&self, addr: &dyn Fn(ItemId) -> String) -> Value {
        let mut v = json!({
            "kind": "infantry", "suits": self.suits, "mechanized": self.mechanized.map(|m| m.name()), "motorized": self.motorized, "walk": self.walk,
            "guns": self.guns.iter().map(|g| g.to_json(addr)).collect::<Vec<_>>(), "strength": self.strength, "divisor": self.divisor, "dented": self.dented,
            "still": self.hiding.still, "range": self.hiding.range, "anti_mech": self.anti_mech, "trained": self.trained, "fireproof": self.fireproof, "weight": self.weight,
            "vibro_claws": self.vibro_claws, "magnets": self.magnets, "burdened": self.burdened, "base_value": self.base_value, "struck": self.struck, "burning": self.burning,
            "swarming": self.swarming, "thrown": self.thrown, "aboard": self.aboard.map(|a| json!([a.carrier, a.outside])), "rides": self.rides, "clamps": self.clamps,
            "pieces": self.pieces.iter().map(|p| json!([addr(p.item), p.crew, p.artillery])).collect::<Vec<_>>(),
            "tools": self.tools.iter().map(|t| json!([addr(t.item), t.carriers, t.shots])).collect::<Vec<_>>(), "packs": self.packs, "feedback": self.feedback,
            "craft": self.craft.map(|c| c.to_json()), "beast": self.beast.map(|x| x.name), "shunt": self.shunt, "sharp": self.sharp, "myomer": self.myomer,
        });
        // written only when set, so that older saves and logs stay as they were
        for (key, set) in [("boosted", self.boosted), ("mech_jump", self.mech_jump)] {
            if set {
                v[key] = json!(true);
            }
        }
        if !self.gear.is_empty() {
            v["gear"] = json!(self.gear);
        }
        if let Some(f) = self.gun_facing {
            v["gun_facing"] = json!(f);
        }
        if !self.drop.is_empty() {
            v["drop"] = json!(self.drop.iter().map(|i| addr(*i)).collect::<Vec<_>>());
        }
        v
    }
    pub fn from_json(v: &Value, item: &dyn Fn(&str) -> ItemId) -> InfantryData {
        let flag = |v: &Value, k: &str| v[k].as_bool().unwrap_or(false);
        let int = |v: &Value, k: &str| v[k].as_i64().unwrap_or_else(|| panic!("a saved infantry unit has no {:?}", k));
        let three = |k: &str| [0, 1, 2].map(|i| v[k][i].as_i64().unwrap_or(0));
        let list = |v: &Value| v.as_array().into_iter().flatten().filter_map(|x| x.as_u64()).map(|x| x as usize).collect::<Vec<_>>();
        InfantryData {
            suits: flag(v, "suits"),
            mechanized: v["mechanized"].as_str().map(|n| Motive::from_name(n).expect("a saved platoon's vehicle type")),
            motorized: flag(v, "motorized"),
            walk: int(v, "walk"),
            guns: v["guns"].as_array().into_iter().flatten().map(|g| Gun::from_json(g, item)).collect(),
            pieces: v["pieces"].as_array().into_iter().flatten().map(|p| Piece { item: item(p[0].as_str().unwrap()), crew: p[1].as_i64().unwrap(), artillery: p[2].as_bool().unwrap() }).collect(),
            gun_facing: v["gun_facing"].as_i64(),
            tools: v["tools"].as_array().into_iter().flatten().map(|t| Tool { item: item(t[0].as_str().unwrap()), carriers: list(&t[1]), shots: t[2].as_i64() }).collect(),
            packs: flag(v, "packs"),
            feedback: v["feedback"].as_i64(),
            strength: int(v, "strength"),
            divisor: v["divisor"].as_f64().unwrap_or(1.0),
            dented: flag(v, "dented"),
            hiding: Hiding { still: three("still"), range: three("range") },
            anti_mech: flag(v, "anti_mech"),
            trained: flag(v, "trained"),
            fireproof: flag(v, "fireproof"),
            weight: int(v, "weight"),
            vibro_claws: int(v, "vibro_claws"),
            magnets: flag(v, "magnets"),
            burdened: flag(v, "burdened"),
            gear: v["gear"].as_array().into_iter().flatten().filter_map(|x| x.as_str()).map(String::from).collect(),
            drop: v["drop"].as_array().into_iter().flatten().filter_map(|x| x.as_str()).map(item).collect(),
            base_value: int(v, "base_value"),
            struck: list(&v["struck"]),
            burning: v["burning"].as_i64().unwrap_or(0),
            swarming: v["swarming"].as_array().map(|a| (a[0].as_u64().unwrap() as usize, a[1].as_i64().unwrap())),
            thrown: v["thrown"].as_i64(),
            aboard: v["aboard"].as_array().map(|a| crate::carriers::Aboard { carrier: a[0].as_u64().unwrap() as usize, outside: a[1].as_bool().unwrap() }),
            rides: flag(v, "rides"),
            clamps: flag(v, "clamps"),
            craft: crate::craft::Craft::from_json(&v["craft"]),
            shunt: flag(v, "shunt"),
            sharp: flag(v, "sharp"),
            myomer: flag(v, "myomer"),
            boosted: flag(v, "boosted"),
            mech_jump: flag(v, "mech_jump"),
            beast: v["beast"].as_str().and_then(|n| BEASTS.iter().find(|x| x.name == n)),
        }
    }
}

// ---- the tables ------------------------------------------------------------------------------------------------------
const TABLES: &str = include_str!("../../../mechsim/infantry.json");

/// `mechsim/infantry.json` (made by tools/build_infantry_db.py), parsed once.
pub fn tables() -> &'static Value {
    static T: OnceLock<Value> = OnceLock::new();
    T.get_or_init(|| serde_json::from_str(TABLES).expect("infantry.json"))
}

/// A name's letters and digits, lower case: the key of the tables.
pub fn norm(name: &str) -> String {
    name.chars().filter(|c| c.is_ascii_alphanumeric()).map(|c| c.to_ascii_lowercase()).collect()
}

fn platoon_weapon(name: &str) -> Option<&'static Value> {
    let t = tables();
    t["platoon_names"][norm(name).as_str()].as_str().map(|k| &t["platoon_weapons"][k])
}

fn suit_weapon(name: &str) -> Option<(&'static str, &'static Value)> {
    static BY_NAME: OnceLock<HashMap<String, &'static str>> = OnceLock::new();
    let t = tables();
    let index = BY_NAME.get_or_init(|| {
        let mut m = HashMap::default();
        for (k, v) in t["suit_weapons"].as_object().unwrap() {
            for n in v["names"].as_array().unwrap() {
                m.insert(n.as_str().unwrap().to_string(), k.as_str());
            }
        }
        m
    });
    index.get(&norm(name)).map(|k| (*k, &t["suit_weapons"][*k]))
}

/// What a 'Mech's or vehicle's weapon is to conventional infantry (TW pp.216-217): "direct" unless the table says otherwise.
pub fn against(name: &str) -> &'static str {
    tables()["against"][norm(name).as_str()].as_str().unwrap_or("direct")
}

// ---- the file --------------------------------------------------------------------------------------------------------
fn marks(v: &Value, c: char) -> bool {
    v["marks"].as_str().is_some_and(|m| m.contains(c))
}

/// The unit without a 'Mech's body: the shell every infantry file fills.
fn shell(text: &str, suits: bool) -> Result<Mech, String> {
    let mut m = Mech::new("biped");
    m.chassis = first(text, "Name").ok_or("no <Name> in the file")?;
    m.model = first(text, "Model").unwrap_or_default();
    m.engine_desc = Some("None".to_string());
    m.armor_desc = Some(if suits { "Battle Armor" } else { "None" }.to_string());
    m.structure_desc = Some("Standard".to_string());
    m.structure_type = StructureType::Standard;
    m.is_industrial = Some(false);
    m.tech_base = first(text, "type");
    m.cockpit_type = Some(String::new());
    m.gyro_type = Some(String::new());
    m.base_heat_sinks = 0;
    m.items.clear();
    m.crits = IndexMap::default();
    m.locations = IndexMap::default();
    m.leg_locations = Vec::new();
    m.limb_locations = Vec::new();
    m.side_torso_child = IndexMap::default();
    m.destroyed_leg_actuators = IndexMap::default();
    m.initial_sensor_slots = 0;
    m.max_armor = IndexMap::default();
    m.max_rear_armor = IndexMap::default();
    m.max_structure = IndexMap::default();
    m.armor_type = IndexMap::default();
    m.gunnery = 4;
    m.piloting = 5; // the Anti-'Mech Skill (TW p.40)
    Ok(m)
}

fn weapon_item(name: &str, kind: &str, range: WeaponRange, damage: i64, rack: Option<i64>, bv: Option<i64>) -> Equipment {
    let mut e = Equipment::new(name, 1, false, None, true, Some(kind.to_string()), false, None, Some("weapon".to_string()), Some(range), Some(damage), Some(0), bv, Some(0.0), rack);
    // no name in it means anything to the rules of the big weapons: what is special about it stands in its `Gun`
    e.canonical = Some("INFANTRYWEAPON".into());
    e.ammo_key = None;
    e
}

fn damage_word(v: &Value) -> &'static str {
    match v["type"].as_str() {
        Some("E") => "Energy",
        Some("M") => "Missile",
        _ => "Ballistic",
    }
}

fn finish(mut m: Mech, data: InfantryData, items: Vec<Equipment>) -> Mech {
    m.crits.insert(SQUAD.to_string(), (0..items.len()).map(Slot::Item).collect());
    m.items = items;
    m.kind_data = Some(Box::new(KindData::Infantry(data)));
    crate::mech_state::snapshot_round_capability(&mut m);
    m
}

/// The range brackets of a range class (TW p.215 shows classes 1 to 3; the rest: MegaMek, Compute.getInfantryRangeMods).
fn reach_of(class: i64) -> WeaponRange {
    let (s, m, l) = match class {
        4 => (4, 8, 12),
        5 => (5, 10, 15),
        6 => (6, 12, 18),
        7 => (7, 14, 21),
        n => (n, 2 * n, 3 * n),
    };
    WeaponRange { long: l, medium: m, min: Some(0), short: s }
}

/// The to-hit modifier of a volley at this range, or None out of range.
pub fn volley_range(reach: i64, touch: i64, distance: i64) -> Option<i64> {
    let steps: &[(i64, i64)] = match reach {
        0 => &[],
        4 => &[(4, 0), (6, 1), (8, 2), (10, 3), (12, 4)],
        5 => &[(5, 0), (7, 1), (10, 2), (12, 3), (15, 4)],
        6 => &[(6, 0), (9, 1), (12, 2), (15, 4), (18, 5)],
        7 => &[(7, 0), (10, 1), (14, 2), (17, 4), (21, 6)],
        n => {
            return match distance {
                0 => Some(touch),
                d if d <= n => Some(0),
                d if d <= 2 * n => Some(2),
                d if d <= 3 * n => Some(4),
                _ => None,
            }
        }
    };
    if distance == 0 { Some(touch) } else { steps.iter().find(|(d, _)| distance <= *d).map(|x| x.1) }
}

/// The modifier into its own hex (TW p.215; the general rule is MegaMek's): close weapons -2, long ones -1, weapons that take a crew +1, a heavy burst
/// weapon -1, a point-blank weapon +1.
fn touch_of(ranged: &Value, others: [Option<&Value>; 2]) -> i64 {
    let base = if ranged["reach"].as_i64().unwrap_or(0) >= 5 { -1 } else { -2 };
    let clumsy = [Some(ranged), others[0], others[1]].into_iter().flatten().any(|w| marks(w, 'e') || w["crew"].as_i64().unwrap_or(1) > 1);
    let burst = marks(ranged, 'b') || others.iter().flatten().any(|w| marks(w, 'b')) || others[0].is_some_and(|p| p["damage"].as_f64().unwrap_or(0.0) > PRIMARY_CAP);
    base + i64::from(marks(ranged, 'p')) + i64::from(clumsy) - i64::from(burst)
}

/// The Battle Value of an infantry weapon.
pub fn weapon_value(name: &str) -> f64 {
    platoon_weapon(name).and_then(|w| w["bv"].as_f64()).unwrap_or(0.0)
}

/// An infantry weapon on a small support vehicle (TM p.300 lets it carry those alone): the item, and the `Gun` that fires it as one trooper would
/// (MegaMek's InfantryWeaponHandler: its damage rounded).
pub fn small_arm(name: &str, item: ItemId) -> Option<(Equipment, Gun)> {
    let w = platoon_weapon(name)?;
    let (reach, per) = (w["reach"].as_i64()?, w["damage"].as_f64()?);
    let e = weapon_item(w["name"].as_str()?, damage_word(w), reach_of(reach), per.round() as i64, None, w["bv"].as_f64().map(|x| x.round() as i64));
    let gun = Gun {
        item,
        fire: Fire::Volley { per, reach, touch: touch_of(w, [None, None]) },
        carriers: Vec::new(),
        tn: 0,
        vsp: false,
        against: if marks(w, 'b') { "burst".into() } else { "direct".into() },
        shots: None,
        on_arm: false,
        flame: false,
        weak: marks(w, 'n'),
        salvo: 1,
        spread: 0,
        special: Special::None,
        pack: false,
    };
    Some((e, gun))
}

/// Kit that does nothing in a battle here: tools, survival gear, communications.
const IDLE_KIT: [&str; 14] = [
    "infantrybridgekit", "fireextinguisher", "vibroshovel", "demolitioncharge", "bridgekit", "searchlight", "handheldsearchlight", "parafoil", "fieldkit", "antimekgear", "sensordispenser", "remotesensordispenser", "medicalkit", "communicationsgear",
];

const TAG_TROOPS: i64 = 1 << 10;
/// Specialist training, by MegaMek's bits, and what each adds to the Battle Value.
const SPECIALISTS: [(i64, f64); 6] = [(0b11_1111, 0.1), (1 << 6, 0.3), (1 << 7, 0.2), (1 << 9, 0.1), (1 << 11, 0.1), (1 << 12, 0.1)];

/// The Speed Factor of the Battle Value (TM p.316).
fn speed_factor(mp: i64) -> f64 {
    ((1.0 + (mp - 5) as f64 / 10.0).powf(1.2) * 100.0).round() / 100.0
}

/// The movement modifier its flying or swimming MP give it (the +1 of an airborne unit counted; TW p.117).
fn craft_tmm(c: &Option<crate::craft::Craft>) -> i64 {
    c.map_or(0, |c| crate::battle_value::tmm(c.mp, !c.water))
}

fn best_tmm(walk: i64, jump: i64) -> i64 {
    crate::battle_value::tmm(walk, false).max(if jump > 0 { crate::battle_value::tmm(jump, true) } else { 0 })
}

/// Battle Value of a round of a suit's missiles: its weight in tons times the BV of a ton (MegaMek, AmmoType.getKgPerShotBV).
fn rounds_value(name: &str) -> f64 {
    let clan = norm(name).starts_with("bacl");
    let Some(kind) = feeds(name) else { return 0.0 };
    let n: f64 = kind.trim_start_matches(|c: char| c.is_alphabetic()).parse().unwrap_or(0.0);
    let (kg, bv) = if kind.starts_with("srm") { (10.0 * n, n + 1.0) } else if kind.starts_with("lrm") { (8.33 * n, if clan && n > 3.0 { n + 2.0 } else { n + 1.0 }) } else if kind.starts_with("advancedsrm") { (10.0 * n, 2.0 * n) } else if kind == "mrm1" { (5.0, 1.0) } else { (0.0, 0.0) };
    kg * bv / 1000.0
}

/// Reads a conventional infantry platoon.
pub fn parse_platoon(db: &crate::equipment::EquipmentDb, text: &str, out: &mut String) -> Result<Mech, String> {
    let motion = first(text, "motion_type").ok_or("no <motion_type> in the file")?;
    use crate::craft::Craft;
    let beast = motion.strip_prefix("Beast:").and_then(|n| BEASTS.iter().find(|x| x.name.eq_ignore_ascii_case(n.trim())));
    let mut craft = beast.filter(|x| x.air + x.sea > 0).map(|x| Craft { breath: x.breath, half: true, ..Craft::new(x.sea > 0, x.air + x.sea) });
    let mut swim = |mp: i64| craft = Some(Craft { half: true, ..Craft::new(true, mp) });
    let (mechanized, motorized, base_walk, base_jump) = match motion.to_lowercase().as_str() {
        _ if beast.is_some() => (None, false, beast.unwrap().ground, 0),
        "motorized scuba" => {
            swim(2);
            (None, false, 1, 0)
        }
        "scuba" => {
            swim(1);
            (None, false, 1, 0)
        }
        "submarine" => {
            swim(3);
            (Some(Motive::Submarine), false, 0, 0)
        }
        "microlite" | "microcopter" => {
            craft = Some(Craft::new(false, if motion.eq_ignore_ascii_case("microlite") { 6 } else { 5 }));
            (Some(Motive::Vtol), false, 1, 0)
        }
        "leg" => (None, false, 1, 0),
        "jump" => (None, false, 1, 3),
        "motorized" => (None, true, 3, 0),
        "tracked" => (Some(Motive::Tracked), false, 3, 0),
        "wheeled" => (Some(Motive::Wheeled), false, 4, 0),
        "hover" => (Some(Motive::Hover), false, 5, 0),
        _ => return Err(format!("{} infantry is not modelled yet", motion)),
    };
    let towed = block(text, "Field Guns Equipment").unwrap_or_default();
    let mut gear = limbs(text)?;
    let (mut shunt, mut sharp, mut comms) = (false, false, false);
    let (mut hide_armor, mut myomer) = (false, false);
    for implant in block(text, "augmentation").unwrap_or_default() {
        match implant.as_str() {
            "artificial_pain_shunt" => shunt = true,
            "dermal_armor" => hide_armor = true,
            "tsm_implant" => myomer = true,
            "enh_mm_implants" | "mm_implants" | "cyber_imp_laser" | "cyber_imp_tele" => sharp = true,
            // probes and radios: nothing in a battle here asks for them
            "boost_comm_implant" | "cyber_imp_visual" | "cyber_imp_audio" => comms = true,
            "gas_effuser_pheromone" => gear.push("pheromone".into()),
            "gas_effuser_toxin" => gear.push("toxin".into()),
            "suicide_implants" => gear.push("suicide".into()),
            "pl_enhanced" | "pl_ienhanced" => {} // the limbs themselves are read above
            _ => return Err(format!("unmodeled implant: {}", implant)),
        }
    }
    let whole = |tag: &str| -> Result<i64, String> { Ok(number(text, tag)?.unwrap_or(0.0) as i64) };
    let (size, squads, second) = (whole("squad_size")?, whole("squadn")?, whole("secondn")?);
    if size < 1 || squads < 1 {
        return Err("a platoon without troopers".into());
    }
    let find = |tag: &str| -> Result<Option<(&'static Value, String)>, String> {
        let Some(n) = first(text, tag) else { return Ok(None) };
        platoon_weapon(&n).map(|w| Some((w, n.clone()))).ok_or_else(|| format!("unmodeled infantry weapon: {}", n))
    };
    let (primary, _) = find("Primary")?.ok_or("no <Primary> in the file")?;
    let secondary = find("Secondary")?.filter(|_| second > 0).map(|x| x.0);
    let training = whole("specialization")?;
    let on = |tag: &str| first(text, tag).is_some_and(|v| v.eq_ignore_ascii_case("true"));

    // kit: its armor's divisor and hiding (TO:AUE pp.129-130)
    let mut armored = number(text, "armordivisor")?.is_some();
    let mut divisor = number(text, "armordivisor")?.unwrap_or(1.0);
    let hide = beast.map_or(1.0, |x| x.divisor);
    let mut encumbered = on("encumberingarmor");
    let (mut camo, mut infrared, mut dest) = (on("sneakcamo"), on("sneakir"), on("dest"));
    let (mut climbing, mut unseen) = (false, on("sneakecm"));
    let mut idle: Vec<String> = Vec::new();
    if comms {
        idle.push("communications and probe implants".into());
    }
    if block(text, "srmMunition").is_some() {
        idle.push("inferno rounds (its SRMs fire the ordinary ones)".into());
    }
    for line in block(text, "Troopers Equipment").unwrap_or_default() {
        let key = norm(line.split(':').next().unwrap_or(""));
        climbing |= key == "antimekgear";
        let kit = &tables()["kits"][key.as_str()];
        if kit.is_object() {
            armored = true;
            divisor = kit["divisor"].as_f64().unwrap_or(1.0);
            encumbered |= kit["slows"] == json!(true);
            camo |= marks(kit, 'c');
            infrared |= marks(kit, 'i');
            dest |= marks(kit, 'd');
            unseen |= marks(kit, 'e');
        } else if key == "lightminesweeper" {
            if !gear.iter().any(|g| g == "sweeper") {
                gear.push("sweeper".into());
            }
        } else if IDLE_KIT.contains(&key.as_str()) {
            idle.push(line.clone());
        } else {
            return Err(format!("unmodeled infantry equipment: {}", line));
        }
    }
    if myomer && !armored {
        divisor = 0.5; // (IO p.81)
    }
    if hide_armor {
        divisor += 1.0; // (IO p.80)
    }
    divisor *= hide;
    // (men trained for TAG are not slowed by it: MegaMek, hasNonEncumberingSecondaryWeaponSpecialization)
    let strong = hide_armor || myomer; // no weapon is too heavy for them (IO pp.80-81)
    let heavy = !strong && second > 1 && secondary.is_some_and(|w| marks(w, 's') && !(marks(w, 't') && training & TAG_TROOPS != 0));
    let mut items = vec![];
    let (mut pieces, pieces_value) = field_pieces(db, &towed, &mut items, out)?;
    if let Some(p) = pieces.first_mut() {
        p.crew = p.crew.min(size * squads); // two published platoons have fewer men than their gun has tons: all of them serve it
    }
    let crawls = pieces.iter().any(|p| p.artillery);
    let mut walk = base_walk;
    if encumbered && beast.is_none() {
        walk = (walk - 1).max(1);
    }
    if let Some(c) = craft.as_mut().filter(|c| !c.water && beast.is_none() && second > 0) {
        c.mp -= 1; // a micro-copter with support weapons (TO:AUE p.136)
    }
    if heavy && beast.is_none() && mechanized != Some(Motive::Tracked) && base_jump == 0 {
        walk = (walk - 1).max(0);
    }
    let jump = if heavy { (base_jump - 1).max(0) } else { base_jump };

    // the platoon's one attack
    let shooters = (size - second).max(0) as f64;
    let first_damage = primary["damage"].as_f64().unwrap_or(0.0);
    let per = (first_damage.min(PRIMARY_CAP) * shooters + secondary.map_or(0.0, |w| w["damage"].as_f64().unwrap_or(0.0)) * second as f64) / size as f64;
    let ranged = secondary.filter(|_| second > 1).unwrap_or(primary);
    let named = ranged;
    let burst = marks(primary, 'b') || secondary.is_some_and(|w| marks(w, 'b')) || first_damage > PRIMARY_CAP;
    let reach = ranged["reach"].as_i64().unwrap_or(0);
    let name = named["name"].as_str().unwrap_or("Rifles").to_string();
    let item = weapon_item(&name, damage_word(named), reach_of(reach), per.ceil().max(1.0) as i64, None, None);
    let gun = Gun {
        item: items.len(),
        fire: Fire::Volley { per, reach, touch: touch_of(ranged, [Some(primary), secondary]) },
        carriers: Vec::new(),
        tn: -i64::from(sharp),
        vsp: false,
        against: if burst { "burst".into() } else { "direct".into() },
        shots: None,
        on_arm: true,
        flame: marks(primary, 'f') || (second > 1 && secondary.is_some_and(|w| marks(w, 'f'))),
        weak: marks(primary, 'n') && secondary.is_none_or(|w| marks(w, 'n')),
        salvo: 0,
        spread: 0,
        special: Special::None,
        pack: false,
    };
    let troopers = size * squads;
    let thrown = find("disposableWeapon")?.map(|x| x.0);

    // Battle Value: the men and their armor, their weapons (twice when they can climb 'Mechs), and their training
    let quick = speed_factor(if crawls { walk.min(1) } else { walk.max(jump).max(craft.map_or(0, |c| c.mp)) });
    let best = best_tmm(if crawls { walk.min(1) } else { walk }, jump).max(craft_tmm(&craft));
    let climbs = mechanized.is_none() && !encumbered && beast.is_none_or(|x| x.size < 2);
    let arms: f64 = [(Some(primary), (size - second.max(0)) * squads), (secondary, second * squads)]
        .into_iter()
        .filter_map(|(w, n)| w.map(|w| w["bv"].as_f64().unwrap_or(0.0) * n as f64 * if climbs && pieces.is_empty() && !marks(w, 'a') { 2.0 } else { 1.0 }))
        .sum();
    let special: f64 = SPECIALISTS.iter().filter(|(bit, _)| training & bit != 0).map(|x| x.1).sum();
    let worth = (troopers as f64 * 1.5 * divisor * (1.0 + best as f64 / 10.0 + 0.2 * (i64::from(dest) + i64::from(camo) + i64::from(infrared)) as f64 + if unseen { 0.1 } else { 0.0 }) + (arms + pieces_value + thrown.map_or(0.0, |w| w["bv"].as_f64().unwrap_or(0.0) * troopers as f64 * 0.2) + if myomer { troopers as f64 * 0.1 } else { 0.0 }) * quick) * (1.0 + special);

    let mut m = shell(text, false)?;
    if motorized || base_jump > 0 {
        m.piloting = 6; // (TW p.40)
    }
    m.mass = Some(number(text, "tonnage")?.unwrap_or(3.0).ceil() as i64);
    m.base_walk_mp = walk;
    m.base_jump_mp = jump;
    m.locations.insert(PLATOON.to_string(), Location { armor: Num::I(0), rear_armor: None, structure: Num::I(troopers), destroyed: false });
    m.max_armor.insert(PLATOON.to_string(), 0);
    m.max_structure.insert(PLATOON.to_string(), troopers);
    m.armor_type.insert(PLATOON.to_string(), ArmorType::Standard);
    let mut hiding = Hiding::default();
    if camo {
        hiding.still = [3, 2, 1];
    }
    if infrared {
        hiding.range = [1, 1, 2];
    }
    if dest {
        hiding = Hiding { still: [1, 0, 0], range: [1, 1, 2] };
    }
    if !idle.is_empty() {
        out.push_str(&format!("NOTE: no effect in play: {}.\n", idle.join(", ")));
    }
    if let Some(c) = craft.as_mut().filter(|_| walk == 0) {
        c.on = true; // it has no other way
    }
    items.push(item);
    let mut guns = vec![gun];
    if let Some(w) = thrown {
        let (reach, per) = (w["reach"].as_i64().unwrap_or(0), 3.0 * w["damage"].as_f64().unwrap_or(0.0));
        guns.push(Gun {
            item: items.len(),
            fire: Fire::Volley { per, reach, touch: touch_of(w, [None, None]) },
            against: if marks(w, 'b') { "burst".into() } else { "direct".into() },
            shots: Some(1),
            on_arm: false,
            flame: marks(w, 'f'),
            weak: marks(w, 'n'),
            special: Special::Once,
            ..guns[0].clone()
        });
        items.push(weapon_item(w["name"].as_str().unwrap_or("Disposable weapon"), damage_word(w), reach_of(reach), per.ceil() as i64, None, None));
    }
    let data = InfantryData {
        suits: false,
        mechanized,
        motorized,
        walk,
        guns,
        pieces,
        gun_facing: None,
        tools: Vec::new(),
        packs: false,
        feedback: None,
        strength: troopers,
        divisor,
        dented: false,
        hiding,
        anti_mech: climbs,
        trained: climbing,
        fireproof: false,
        weight: 0,
        vibro_claws: 0,
        magnets: false,
        burdened: false,
        drop: Vec::new(),
        base_value: worth.round() as i64,
        struck: Vec::new(),
        burning: 0,
        swarming: None,
        thrown: None,
        aboard: None,
        rides: false,
        clamps: false,
        craft,
        beast,
        shunt,
        sharp,
        myomer,
        boosted: false,
        mech_jump: false,
        gear,
    };
    Ok(finish(m, data, items))
}

/// Enhanced prosthetic limbs (IO p.84): what each enhancement adds. Weapons add damage a trooper in the platoon's own hex (the book's +2 to swing the
/// melee ones is not applied: the platoon rolls once); a grappler line and climbing claws help the anti-'Mech attack.
fn limbs(text: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for slot in 1..=4 {
        let Some(kind) = block(text, &format!("prostheticEnhancement{slot}")).and_then(|b| b.first().cloned()) else { continue };
        let count = number(text, &format!("prostheticEnhancement{slot}Count"))?.unwrap_or(1.0);
        let damage = match norm(&kind).as_str() {
            "laser" => 0.11,
            "ballistic" => 0.01,
            "needler" => 0.04,
            "shotgun" | "sonicstunner" | "smg" | "submachinegun" => 0.05,
            "blade" => 0.02,
            "shocker" => 0.04,
            "vibroblade" | "rumal" | "garrote" | "rumalgarrote" => 0.14,
            "climbingclaws" => {
                out.push("claws".to_string());
                0.02
            }
            "grappler" | "grapplerline" => {
                out.push("grapple".to_string());
                0.0
            }
            _ => return Err(format!("unmodeled prosthetic enhancement: {}", kind)),
        };
        if damage > 0.0 {
            out.push(format!("limbs:{}", damage * count));
        }
    }
    Ok(out)
}

/// Weights of guns the equipment table has no tonnage for (MegaMek's weapon classes).
const GUN_TONS: [(&str, f64); 19] = [
    ("islbxac2", 6.0), ("islbxac5", 8.0), ("islbxac10", 11.0), ("islbxac20", 14.0), ("cllbxac2", 5.0), ("cllbxac5", 7.0), ("cllbxac10", 10.0), ("cllbxac20", 12.0),
    ("clultraac2", 5.0), ("clultraac5", 7.0), ("clultraac10", 10.0), ("clultraac20", 12.0), ("clrotaryac2", 8.0), ("clrotaryac5", 10.0),
    ("clprotomechac2", 3.5), ("clprotomechac4", 4.5), ("clprotomechac8", 5.5), ("isarrowiv", 15.0), ("clarrowiv", 12.0),
];

/// Reads the field guns or the artillery piece of a platoon (TO:AUE pp.122-123) into `items`: them, and the Battle Value they and their rounds add.
fn field_pieces(db: &crate::equipment::EquipmentDb, lines: &[String], items: &mut Vec<Equipment>, out: &mut String) -> Result<(Vec<Piece>, f64), String> {
    let (mut pieces, mut value) = (Vec::new(), 0.0);
    let mut special = Default::default();
    for line in lines {
        if db.lookup_equipment(line).is_none() {
            return Err(format!("unmodeled field gun: {}", line));
        }
        let Some(Slot::Item(id)) = crate::mtf_parser::build_crit_list(db, std::slice::from_ref(line), &mut special, false, items, out).pop() else { return Err(format!("unmodeled field gun: {}", line)) };
        let it = &mut items[id];
        it.heat = it.heat.map(|_| 0);
        it.is_explosive = false; // no explosion of gun or rounds hurts the platoon (TO:AUE p.123)
        value += crate::battle_value::listed_value(db, line);
        if it.category.as_deref() == Some("weapon") {
            let key = norm(line);
            let listed = GUN_TONS.iter().find(|(n, _)| *n == key).map(|x| x.1);
            let tons = it.tonnage.or(listed).ok_or_else(|| format!("a field gun of unknown weight: {}", line))?.ceil() as i64;
            let artillery = ["thumper", "sniper", "longtom", "arrowiv"].iter().any(|k| key.contains(k));
            pieces.push(Piece { item: id, crew: if artillery { tons } else { tons.max(2) }, artillery });
        }
    }
    Ok((pieces, value))
}

/// Has this field piece the troopers it needs? They are counted off in the order of the list: the last guns fall silent first, and for good (TO:AUE p.123).
pub fn manned(m: &Mech, w: ItemId) -> bool {
    let Some(d) = m.infantry() else { return false };
    let Some(at) = d.pieces.iter().position(|p| p.item == w) else { return false };
    d.pieces[..=at].iter().map(|p| p.crew).sum::<i64>() <= alive(m)
}

pub fn piece(m: &Mech, w: ItemId) -> Option<&Piece> {
    m.infantry()?.pieces.iter().find(|p| p.item == w)
}

/// Does the platoon still serve a field gun or an artillery piece?
pub fn serves_pieces(m: &Mech) -> bool {
    m.infantry().is_some_and(|d| d.pieces.iter().any(|p| manned(m, p.item)))
}

/// Battle armor's weapons with rules of their own that are not built yet.
const UNBUILT_SUIT: [&str; 0] = [];
/// Weapons without a part in the battle yet: the squad fights without them, and says so (INTEGRATION__BACKLOG.md C6c).
/// Battle armor equipment with nothing to do in a battle here. (Armor kinds are read from `armor_type`; manipulators from their own names.)
const IDLE_SUIT: [&str; 18] = [
    "baapmount", "basearchlight", "hhsearchlight", "baextendedlifesupport", "bacuttingtorch", "basalvagearm", "bacargolifter", "bamea", "baparafoil", "baindustrialdrill", "isbaspaceoperationsadaptation",
    "missionequipmentstorage", "isbaremotesensordispenser", "isbaheatsensor", "bapowerpack", "babattlemechniu", "bajumpjet",
    "bamagneticclamp",
];

/// Battle armor equipment that IS played, by `parse_suits`: VTOL and underwater jets (the flight and swimming of the file's motion type), the boosters and
/// partial wing (their MP), the camo system (harder to hit when it has moved little, TW p.228).
const APPLIED_SUIT: [&str; 7] = ["bavtol", "baumu", "bajumpbooster", "bapartialwing", "bamechanicaljumpbooster", "clbamyomerbooster", "camosystem"];

/// Of these, what has no use on a daylight battlefield with no airdrop and no salvage: it changes nothing, so a unit with it is played whole. The rest
/// would change a battle and wait to be built (the unit list says so, and the website leaves those units out).
const HARMLESS_SUIT: [&str; 16] = [
    "bamea", "isbaheatsensor", "basearchlight", "hhsearchlight", "baextendedlifesupport", "isbaspaceoperationsadaptation", "basalvagearm", "bacargolifter", "bacuttingtorch", "baindustrialdrill",
    "baparafoil", "missionequipmentstorage", "bapowerpack", "babattlemechniu", "bamagneticclamp", "isbaremotesensordispenser",
];

/// The name the rules for 'Mech electronics know a suit's gear by (TW p.228; TO:AUE p.110 for C3): an ECM suite (its field is the squad's own hex,
/// `electronics::field_radius`), an active probe, improved sensors (a probe of 2 hexes), or the squad's C3 Slave or C3i computer.
fn suit_electronics(key: &str) -> Option<&'static str> {
    if key == "isbaapds" {
        return Some("BA APDS"); // the squad's anti-missile system (ams.rs `screen`; IO pp.91-92)
    }
    Some(match key {
        _ if key.contains("angelecm") => "BA Angel ECM Suite",
        _ if key.ends_with("baecm") => "BA ECM Suite",
        _ if key.contains("improvedsensors") => "BA Improved Sensors",
        _ if key.contains("activeprobe") => "BA Light Active Probe",
        _ if key.contains("c3i") => "BA C3i Computer",
        _ if key.contains("bac3") || key.contains("isbc3") || key == "battlearmorc3" => "BA C3 Slave",
        _ => return None,
    })
}

/// (the armor's name, the rule it follows, its hiding, does it resist fire)
fn suit_armor(code: i64) -> Result<(&'static str, ArmorType, Hiding, bool), String> {
    let range = |r: [i64; 3]| Hiding { still: [0; 3], range: r };
    Ok(match code {
        -1 | 28 => ("Standard", ArmorType::Standard, Hiding::default(), false),
        29 => ("Standard (Prototype)", ArmorType::Standard, Hiding::default(), false),
        30 => ("Advanced", ArmorType::Standard, Hiding::default(), false),
        31 => ("Basic Stealth", ArmorType::Standard, range([0, 1, 2]), false),
        32 => ("Stealth", ArmorType::Standard, range([1, 1, 2]), false),
        33 => ("Improved Stealth", ArmorType::Standard, range([1, 2, 3]), false),
        34 => ("Prototype Stealth", ArmorType::Standard, range([0, 1, 2]), false),
        35 => ("Fire Resistant", ArmorType::Standard, Hiding::default(), true),
        36 => ("Mimetic", ArmorType::Standard, Hiding { still: [3, 2, 1], range: [0; 3] }, false),
        37 => ("Reflective", ArmorType::Reflective, Hiding::default(), false),
        38 => ("Reactive", ArmorType::Reactive, Hiding::default(), false),
        n => return Err(format!("unknown battle armor type {}", n)),
    })
}

/// One line of a suit's equipment, its marks read off ("CLBASRM2:Body", "InfantryAssaultRifle:APM", "BA-SRM2 Ammo:Body:Shots2#").
struct SuitLine {
    key: String,
    name: String,
    place: String,
    support: bool,
    shots: i64,
    trooper: Option<usize>,
}

fn suit_line(raw: &str, trooper: Option<usize>) -> SuitLine {
    let mut parts = raw.split(':');
    let name = parts.next().unwrap_or("").trim().to_string();
    let mut line = SuitLine { key: norm(&name), name, place: "Body".into(), support: false, shots: 1, trooper };
    for p in parts {
        let p = p.trim();
        if p.eq_ignore_ascii_case("SSWM") {
            line.support = true;
        } else if let Some(n) = p.strip_prefix("Shots").and_then(|n| n.trim_end_matches('#').parse::<i64>().ok()) {
            line.shots = n;
        } else if ["Body", "LA", "RA", "TU", "DWP", "APM"].contains(&p) && line.place != "APM" && line.place != "DWP" {
            line.place = p.to_string();
        }
    }
    line
}

/// The missile kind an ammunition line and a launcher share: "srm2", "lrm4"...
fn feeds(name: &str) -> Option<String> {
    let k = norm(name);
    ["advancedsrm", "srm", "lrm", "mrm"].iter().find_map(|f| {
        let rest = &k[k.find(f)? + f.len()..];
        let digits: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
        (!digits.is_empty()).then(|| format!("{}{}", f, digits))
    })
}

/// Reads a squad, Point or Level I of battle armor.
/// A battle armor file's text with a squad of `n` suits, one to six (FORCES "suits"; the owner, 2026-12-23: "Can be configured down to 1 and up to 6 via unit
/// configuration"). A trooper the file has no equipment for carries what its last one does. Any other unit's text comes back as it was.
pub fn with_suits(text: &str, n: i64) -> Result<std::borrow::Cow<'_, str>, String> {
    if !first(text, "UnitType").is_some_and(|t| t == "BattleArmor") {
        return Ok(text.into());
    }
    if !(1..=6).contains(&n) {
        return Err(format!("battle armor of {} suits (one to six can play)", n));
    }
    let (open, close) = ("<Trooper Count>", "</Trooper Count>");
    let (before, rest) = text.split_once(open).ok_or("no <Trooper Count> in the file")?;
    let (_, after) = rest.split_once(close).ok_or("no </Trooper Count> in the file")?;
    let mut new = format!("{}{}\n{}\n{}{}", before, open, n, close, after);
    let own = |t: i64| block(text, &format!("Trooper {} Equipment", t));
    if let Some(last) = (1..=6).rev().find_map(|t| own(t).map(|_| t)) {
        for t in last + 1..=n {
            new.push_str(&format!("\n<Trooper {t} Equipment>\n{}\n</Trooper {t} Equipment>\n", own(last).unwrap().join("\n")));
        }
    }
    Ok(new.into())
}

pub fn parse_suits(text: &str, out: &mut String) -> Result<Mech, String> {
    let motion = first(text, "motion_type").ok_or("no <motion_type> in the file")?;
    if !["leg", "jump", "vtol", "umu"].contains(&motion.to_lowercase().as_str()) {
        return Err(format!("{} battle armor is not modelled yet", motion));
    }
    let whole = |tag: &str| -> Result<i64, String> { Ok(number(text, tag)?.unwrap_or(0.0) as i64) };
    let troopers = whole("Trooper Count")? as usize;
    if !(1..=6).contains(&troopers) {
        return Err(format!("battle armor of {} troopers", troopers));
    }
    let weight = whole("weightclass")?;
    let biped = first(text, "chassis").is_none_or(|c| c.eq_ignore_ascii_case("biped"));
    let (armor_name, armor_kind, mut hiding, fireproof) = suit_armor(number(text, "armor_type")?.unwrap_or(-1.0) as i64)?;
    let armor = whole("armor")?;
    let clan = first(text, "type").is_some_and(|t| t.starts_with("Clan"));

    let mut lines: Vec<SuitLine> = Vec::new();
    for tag in ["Squad Equipment", "Point Equipment", "slotless_equipment"] {
        lines.extend(block(text, tag).unwrap_or_default().iter().map(|l| suit_line(l, None)));
    }
    for t in 1..=troopers {
        lines.extend(block(text, &format!("Trooper {} Equipment", t)).unwrap_or_default().iter().map(|l| suit_line(l, Some(t))));
    }
    let has = |k: &str| lines.iter().any(|l| l.key == k);
    let count = |k: &[&str]| lines.iter().filter(|l| k.contains(&l.key.as_str()) && l.trooper.is_none_or(|t| t == 1)).count() as i64;

    let mut items: Vec<Equipment> = Vec::new();
    let mut guns: Vec<Gun> = Vec::new();
    let mut unknown: Vec<String> = Vec::new();
    let mut idle: Vec<String> = Vec::new();
    let mut tools: Vec<Tool> = Vec::new();
    let mut rifles: Option<(&'static Value, Vec<usize>)> = None;
    let mut electronics: Vec<&'static str> = Vec::new();
    // pop-up mines: a line for each launcher (empty: one on every trooper); mine dispensers: who carries each (empty: every trooper)
    let mut popups: Vec<Option<usize>> = Vec::new();
    let mut drop: Vec<ItemId> = Vec::new();
    let mut dispensers: Vec<Option<usize>> = Vec::new();
    let mut bombs: Vec<Option<usize>> = Vec::new();
    // the same weapon on the same place of several suits is one attack (TW p.218); two on one suit are two
    let mut placed: Vec<(String, String, Option<usize>, usize)> = Vec::new();
    for l in &lines {
        if l.key.contains("ammo") && (feeds(&l.name).is_some() || l.key.contains("narc") || l.key.contains("taser") || l.key.contains("minelauncher") || l.key.contains("minedispenser") || l.key.contains("microbomb") || l.key.contains("tubeartillery")) {
            continue; // counted below
        }
        if l.key.contains("detachableweaponpack") {
            continue; // what it holds is a line of its own
        }
        if l.key.contains("minelauncher") || l.key.contains("popupmine") {
            popups.push(l.trooper);
            continue;
        }
        if l.key.contains("microbomb") {
            bombs.push(l.trooper);
            continue;
        }
        if l.key.contains("minedispenser") {
            dispensers.push(l.trooper);
            continue;
        }
        if let Some(name) = suit_electronics(&l.key) {
            if !electronics.contains(&name) {
                electronics.push(name); // the squad's, however many suits carry it
            }
            continue;
        }
        if let Some((_, w)) = suit_weapon(&l.name) {
            if UNBUILT_SUIT.iter().any(|x| l.key.contains(x)) {
                unknown.push(l.name.clone());
                continue;
            }
            let tag = l.key.contains("tag");
            if tag || l.key.contains("narc") {
                let reach = |i: usize| w["range"][i].as_i64().unwrap();
                let range = WeaponRange { min: Some(0), short: reach(1), medium: reach(2), long: reach(3) };
                // each trooper fires its own Narc (TW p.229); one TAG is as good as four, while a suit that carries one lives
                let own = l.trooper.map_or_else(|| (1..=troopers).collect::<Vec<_>>(), |t| vec![t]);
                let groups: Vec<Vec<usize>> = if tag { vec![own] } else { own.into_iter().map(|t| vec![t]).collect() };
                for carriers in groups {
                    if let (true, Some(t)) = (tag, tools.iter_mut().find(|t| t.shots.is_none())) {
                        t.carriers.extend(carriers);
                        continue;
                    }
                    let rounds: i64 = lines.iter().filter(|a| a.key.contains("narcammo") && a.trooper.is_none_or(|t| t == carriers[0])).map(|a| a.shots).sum();
                    let mut e = weapon_item(if tag { "Light TAG" } else { "Compact Narc" }, damage_word(w), range.clone(), 0, None, w["bv"].as_f64().map(|x| x as i64));
                    e.canonical = Some(if tag { "LIGHTTAG" } else { "COMPACTNARC" }.into());
                    items.push(e);
                    tools.push(Tool { item: items.len() - 1, carriers, shots: (!tag).then_some(rounds) });
                }
                continue;
            }
            let special = if l.key.contains("lbx") { Special::Lbx } else if l.key.contains("plasmarifle") { Special::Plasma } else if l.key.contains("taser") { Special::Taser } else { Special::None };
            let who: Vec<usize> = if special == Special::Taser && l.trooper.is_none() { (1..=troopers).collect() } else if l.support { vec![1] } else { l.trooper.into_iter().collect() };
            if let (Some(t), false) = (l.trooper, l.support) {
                if let Some((.., g)) = placed.iter().find(|(k, p, last, _)| *k == l.key && *p == l.place && last.is_some_and(|x| x < t)).cloned() {
                    guns[g].carriers.push(t);
                    let row = placed.iter_mut().find(|r| r.3 == g).unwrap();
                    row.2 = Some(t);
                    continue;
                }
                placed.push((l.key.clone(), l.place.clone(), Some(t), guns.len()));
            }
            let n = |i: usize| w["range"][i].as_i64().unwrap();
            let missile = w["type"] == json!("M");
            let rack = if missile || special == Special::Lbx { w["rack"].as_i64().unwrap_or(0) } else { 0 };
            // a missile's damage by its kind: 2 a short-range one, 1 any other (TW p.303's table)
            let each = if missile { if l.key.contains("srm") { 2 } else { 1 } } else if special == Special::Lbx { 1 } else { w["damage"].as_i64().unwrap() };
            let bv = w["bv"].as_f64().map(|x| x as i64);
            let name = w["name"].as_str().unwrap();
            // the tube gun is artillery (TO:AUE p.96; `weapon_profiles::artillery_of`): its ranges are the artillery's, its rounds counted by the squad's volley
            let tube = l.key.contains("tubeartillery");
            let range = if tube { WeaponRange { min: Some(0), short: 17, medium: 17, long: 17 } } else { WeaponRange { min: Some(n(0)), short: n(1), medium: n(2), long: n(3) } };
            let rounds = tube.then(|| lines.iter().filter(|a| a.key.contains("tubeartilleryammo") && (a.trooper.is_none() || a.trooper == l.trooper)).map(|a| a.shots).sum::<i64>());
            items.push(weapon_item(name, damage_word(w), range, each, None, bv));
            if !clan && missile && l.place == "Body" {
                drop.push(items.len() - 1);
            }
            let vsp = l.key.contains("vsp");
            let tn = if vsp { 0 } else if l.key.contains("pulse") { if l.key.contains("er") && !l.key.contains("micropulse") { -1 } else { -2 } } else if l.key.contains("heavy") && l.key.contains("laser") { 1 } else if ["barl", "mrm", "taser"].iter().any(|k| l.key.contains(k)) { 1 } else { 0 };
            guns.push(Gun {
                item: items.len() - 1,
                fire: Fire::Suit { each, rack },
                carriers: who,
                tn,
                vsp,
                against: match special {
                    Special::Lbx => "cluster".into(),
                    Special::Plasma => "plasma".into(),
                    _ => against(w["names"][0].as_str().unwrap()).to_string(),
                },
                shots: if tube { rounds } else if special == Special::Taser { Some(1) } else if missile { Some(if w["once"] == json!(true) { 1 } else { 0 }) } else { None },
                on_arm: ["LA", "RA", "APM"].contains(&l.place.as_str()),
                flame: l.key.contains("flamer"),
                weak: false,
                salvo: 0,
                spread: if l.key.contains("advancedsrm") { 1 } else if l.key.contains("mrm") { -1 } else { 0 },
                special,
                pack: l.place == "DWP",
            });
        } else if let Some(w) = platoon_weapon(&l.name) {
            let r = rifles.get_or_insert((w, Vec::new()));
            r.1.extend(l.trooper.filter(|t| !r.1.contains(t)));
        } else if l.key.contains("manipulator") || l.key.contains("claw") || l.key.contains("glove") || IDLE_SUIT.contains(&l.key.as_str()) || APPLIED_SUIT.contains(&l.key.as_str()) {
            if !l.key.contains("claw") && !l.key.contains("manipulator") && !l.key.contains("glove") && !["bajumpjet", "baapmount"].contains(&l.key.as_str()) {
                if APPLIED_SUIT.contains(&l.key.as_str()) {
                    continue;
                }
                idle.push(l.name.clone());
            }
        } else if !["advanced", "mimetic", "fireresistant", "stealth", "laserreflective", "reactive", "standard"].iter().any(|a| l.key.contains(a)) {
            unknown.push(l.name.clone());
        }
    }
    if !unknown.is_empty() {
        unknown.sort();
        unknown.dedup();
        return Err(format!("unmodeled battle armor equipment: {}", unknown.join(", ")));
    }
    // missiles: each launcher's own share of the rounds of its kind on one suit
    for g in guns.iter_mut().filter(|g| g.shots == Some(0)) {
        let name = &items[g.item].name;
        let kind = feeds(name);
        let one = |l: &&SuitLine| l.key.contains("ammo") && feeds(&l.name) == kind && (l.trooper.is_none() || g.carriers.first() == l.trooper.as_ref());
        let rounds: i64 = lines.iter().filter(one).map(|l| l.shots).sum();
        let launchers = lines.iter().filter(|l| !l.key.contains("ammo") && suit_weapon(&l.name).is_some() && feeds(&l.name) == kind && (l.trooper.is_none() || l.trooper.as_ref() == g.carriers.first())).count().max(1) as i64;
        g.shots = Some(rounds / launchers);
        if rounds == 0 {
            return Err(format!("{} without ammunition in the file", name));
        }
    }
    if let Some((w, who)) = rifles {
        let reach = w["reach"].as_i64().unwrap_or(1);
        items.push(weapon_item(w["name"].as_str().unwrap(), damage_word(w), reach_of(reach), 1, None, w["bv"].as_f64().map(|x| x as i64)));
        guns.push(Gun {
            item: items.len() - 1,
            fire: Fire::Volley { per: w["damage"].as_f64().unwrap().min(PRIMARY_CAP), reach, touch: touch_of(w, [None, None]) },
            carriers: who,
            tn: 0,
            vsp: false,
            against: if marks(w, 'b') { "burst".into() } else { "direct".into() },
            shots: None,
            on_arm: false, // a swarm leaves anti-personnel weapons out (TW p.223)
            flame: false,
            weak: marks(w, 'n'),
            salvo: 0,
            spread: 0,
            special: Special::None,
            pack: false,
        });
    }

    // one attack for the whole squad, of as many mines as the player sends (TW p.229)
    if !popups.is_empty() {
        let mines: i64 = popups.iter().map(|t| if t.is_none() { troopers as i64 } else { 1 }).sum();
        let mut who: Vec<usize> = if popups.contains(&None) { Vec::new() } else { popups.iter().flatten().copied().collect() };
        who.sort_unstable();
        who.dedup();
        items.push(weapon_item("Pop-Up Mine", "Ballistic", WeaponRange { long: 1, medium: 1, min: Some(0), short: 1 }, 4, None, None));
        guns.push(Gun {
            item: items.len() - 1,
            fire: Fire::Suit { each: 4, rack: 0 },
            carriers: who,
            tn: 0,
            vsp: false,
            against: "direct".into(),
            shots: Some(mines),
            on_arm: false,
            flame: false,
            weak: false,
            salvo: 0,
            spread: 0,
            special: Special::PopUp,
            pack: false,
        });
    }
    // bomb racks: one drop apiece, the whole squad's together
    if !bombs.is_empty() {
        items.push(weapon_item("Bomb Rack", "Ballistic", WeaponRange { long: 1, medium: 1, min: Some(0), short: 1 }, 2, None, None));
        guns.push(Gun {
            item: items.len() - 1,
            fire: Fire::Suit { each: 2, rack: 0 },
            carriers: bombs.iter().flatten().copied().collect(),
            tn: 0,
            vsp: false,
            against: "direct".into(),
            shots: Some(bombs.iter().filter(|t| t.is_none_or(|t| Some(t) == bombs[0])).count() as i64),
            on_arm: false,
            flame: false,
            weak: false,
            salvo: 0,
            spread: 0,
            special: Special::Bomb,
            pack: false,
        });
    }
    // one dispenser on every trooper it names (all of them for a squad's line), so that each may carry its own kind of mine (TO:AUE p.137)
    let dispensers: Vec<usize> = dispensers.into_iter().flat_map(|t| t.map_or_else(|| (1..=troopers).collect(), |t| vec![t])).collect();
    for who in dispensers {
        items.push(Equipment::new("BA Mine Dispenser", 1, false, None, false, None, false, None, Some("equipment".to_string()), None, None, Some(0), None, Some(0.0), None));
        tools.push(Tool { item: items.len() - 1, carriers: vec![who], shots: None });
    }
    // electronics stand beside the guns (nothing counts on their places), and the 'Mech rules find them by name
    for name in &electronics {
        items.push(Equipment::new(name, 1, false, None, false, None, false, None, Some("equipment".to_string()), None, None, Some(0), None, Some(0.0), None));
    }

    // movement (MegaMek's BattleArmor.getWalkMP / getJumpMP for the devices)
    let mut walk = whole("cruiseMP")?;
    let mut jump = whole("jumpingMP")?;
    // (VTOL and UMU MP are in the file's jump line)
    let craft = ["vtol", "umu"].contains(&motion.to_lowercase().as_str()).then(|| crate::craft::Craft::new(motion.eq_ignore_ascii_case("umu"), std::mem::take(&mut jump)));
    if has("clbamyomerbooster") {
        walk += if weight >= 3 { 1 } else { 2 };
    } else if has("bamechanicaljumpbooster") {
        walk += 1;
    }
    let jets = jump > 0;
    if jump == 0 && craft.is_none_or(|c| c.water) && has("bamechanicaljumpbooster") {
        jump = 1;
    }
    if jump > 0 {
        // (a Jump Booster adds nothing to a mechanical booster's jump, TO:AUE p.98)
        jump += i64::from(has("bapartialwing")) + i64::from(jets && has("bajumpbooster"));
    }
    let burdened = !clan && lines.iter().any(|l| l.place == "Body" && !l.key.contains("ammo") && suit_weapon(&l.name).is_some_and(|w| w.1["type"] == json!("M")));
    if has("camosystem") {
        hiding.still = [2, 1, 0].map(|x: i64| x.max(0));
    }
    let packs = guns.iter().any(|g| g.pack);
    for g in guns.iter_mut().filter(|g| g.special == Special::Taser) {
        g.shots = Some(g.carriers.len() as i64);
    }
    let gloves = count(&["baarmoredglove"]);
    let plain = count(&["babasicmanipulator", "babasicmanipulatormineclearance"]);
    let claws = lines.iter().filter(|l| l.key.contains("claw")).count();
    let vibro_claws = count(&["babattleclawvibro", "baheavybattleclawvibro"]);
    // who can hold on to a carrier (Tech Manual; as MegaMek reads it): any with clamps, else hands or claws, and no assault suit
    let clamps = has("bamagneticclamp") || lines.iter().any(|l| l.key.contains("magneticclamp"));
    let rides = biped && (clamps || weight <= 3 && (plain > 0 || claws > 0) || weight <= 1 && gloves > 1);
    // (suits with UMUs climb only what stands in water, TM p.166, which is not built)
    let anti_mech = biped && craft.is_none_or(|c| !c.water) && weight <= 2 && (claws > 0 || (weight <= 1 && gloves >= 2) || plain >= 2);

    // Battle Value: a suit's, averaged over the squad, times the squad's size factor; missiles on the body keep it off 'Mechs
    let anti_mech_now = anti_mech && !burdened;
    let best = best_tmm(walk, jump).max(craft_tmm(&craft));
    let camo = lines.iter().any(|l| l.key == "camosystem");
    let factor = 1.1 + best as f64 / 10.0 + if camo { 0.2 } else { 0.0 } + if armor_name == "Improved Stealth" { 0.3 } else if armor_name.contains("Stealth") { 0.2 } else { 0.0 } + if armor_name == "Mimetic" { 0.3 } else { 0.0 };
    let sensors = lines.iter().any(|l| l.key.contains("improvedsensors")) as i64 + lines.iter().any(|l| l.key.contains("activeprobe")) as i64;
    let screen = if lines.iter().any(|l| l.key.contains("angelecm")) { 2 } else { lines.iter().any(|l| l.key.ends_with("baecm")) as i64 };
    let special = fireproof || matches!(armor_kind, ArmorType::Reflective | ArmorType::Reactive);
    let defence = (armor as f64 * if special { 3.5 } else { 2.5 } + 1.0 + (sensors + screen) as f64) * factor;
    let one = |t: usize| -> f64 {
        let mut arms = 0.0;
        for l in lines.iter().filter(|l| l.trooper.is_none_or(|x| x == t)) {
            if l.key.contains("ammo") {
                arms += rounds_value(&l.name) * l.shots as f64;
            } else if l.key.contains("minedispenser") {
                arms += 8.0;
            } else if let Some((_, w)) = suit_weapon(&l.name) {
                let bv = w["bv"].as_f64().unwrap_or(0.0) / if l.support { troopers as f64 } else { 1.0 };
                let climbs = anti_mech_now && w["type"] != json!("M") && l.place != "Body";
                arms += bv * if climbs { 2.0 } else { 1.0 };
            } else if let Some(w) = platoon_weapon(&l.name).filter(|_| l.trooper.is_none() && l.key != "infantryassaultrifle") {
                arms += w["bv"].as_f64().unwrap_or(0.0);
            } else if anti_mech_now && l.key.contains("claw") && (l.key.contains("vibro") || l.key.contains("magnet")) {
                arms += if l.key.contains("magnet") { 1.5 } else { 1.0 };
            }
        }
        defence + arms * speed_factor(walk.max(jump).max(craft.map_or(0, |c| c.mp)))
    };
    let worth = (1..=troopers).map(one).sum::<f64>() * (0.9 + 0.1 * troopers as f64);

    let mut m = shell(text, true)?;
    m.armor_desc = Some(armor_name.to_string());
    m.mass = Some(troopers as i64);
    m.base_walk_mp = walk;
    m.base_jump_mp = jump;
    for t in 1..=troopers {
        let l = suit_name(t);
        m.locations.insert(l.clone(), Location { armor: Num::I(armor), rear_armor: None, structure: Num::I(1), destroyed: false });
        m.max_armor.insert(l.clone(), armor);
        m.max_structure.insert(l.clone(), 1);
        m.armor_type.insert(l, armor_kind);
    }
    if !idle.is_empty() {
        idle.sort();
        idle.dedup();
        let (harmless, waiting): (Vec<String>, Vec<String>) = idle.into_iter().partition(|n| HARMLESS_SUIT.contains(&norm(n).as_str()));
        for (list, yet) in [(harmless, ""), (waiting, " yet")] {
            if !list.is_empty() {
                out.push_str(&format!("NOTE: no effect in play{}: {}.\n", yet, list.join(", ")));
            }
        }
    }
    let tools_laden = tools.iter().any(|t| t.shots.is_some()); // compact Narcs, wherever they sit and whoever built the suit (TW p.229)
    let data = InfantryData {
        suits: true,
        mechanized: None,
        motorized: false,
        walk,
        guns,
        pieces: Vec::new(),
        gun_facing: None,
        tools,
        packs,
        feedback: None,
        strength: troopers as i64,
        divisor: 1.0,
        dented: false,
        hiding,
        anti_mech,
        trained: true,
        fireproof,
        weight,
        vibro_claws,
        magnets: has("babattleclawmagnets"),
        burdened: burdened || tools_laden,
        drop,
        base_value: worth.round() as i64,
        struck: Vec::new(),
        burning: 0,
        swarming: None,
        thrown: None,
        aboard: None,
        rides,
        clamps,
        craft,
        beast: None,
        shunt: false,
        sharp: false,
        myomer: false,
        boosted: has("clbamyomerbooster"),
        // (a suit with jets of its own jumps on those: the booster's jump neither adds to theirs nor replaces it)
        mech_jump: has("bamechanicaljumpbooster") && !jets && jump > 0,
        gear: Vec::new(),
    };
    Ok(finish(m, data, items))
}

pub fn suit_number(location: &str) -> usize {
    location.rsplit(' ').next().and_then(|n| n.parse().ok()).expect("a suit's location")
}

/// The Anti-'Mech Skill: a platoon without the training and the gear for it has 8, whatever its crew's numbers (TW p.40).
pub fn anti_mech_skill(m: &Mech) -> i64 {
    match m.infantry() {
        Some(d) if !d.trained => UNTRAINED,
        _ => m.piloting,
    }
}

pub fn suit_name(t: usize) -> String {
    format!("Trooper {}", t)
}

// ---- the unit's state ------------------------------------------------------------------------------------------------
/// Troopers still alive.
pub fn alive(m: &Mech) -> i64 {
    match m.infantry() {
        Some(d) if d.suits => m.locations.values().filter(|l| !l.destroyed).count() as i64,
        Some(_) => m.locations[PLATOON].structure.f() as i64,
        None => 0,
    }
}

/// Is this suit alive?
pub fn suit_alive(m: &Mech, t: usize) -> bool {
    m.locations.get(&suit_name(t)).is_some_and(|l| !l.destroyed)
}

/// The troopers that fire this weapon now.
pub fn firing(m: &Mech, g: &Gun) -> i64 {
    if m.infantry().is_none() {
        return 1; // the one gun of a small support vehicle
    }
    if g.carriers.is_empty() { alive(m) } else { g.carriers.iter().filter(|t| suit_alive(m, **t)).count() as i64 }
}

pub fn cause_of_loss(m: &Mech) -> Option<String> {
    (alive(m) == 0).then(|| "All Troopers Lost".to_string())
}

/// It has a choice of attacks and makes one: field guns, disposable weapons or its own arms (TO:AUE pp.116, 123).
pub fn one_of_two(m: &Mech) -> bool {
    serves_pieces(m) || m.infantry().is_some_and(|d| d.guns.iter().any(|g| g.special == Special::Once && g.shots != Some(0)))
}

/// A platoon that carries its heavy weapons on foot has no Ground MP: it moves one hex, or it fires (TW p.213).
pub fn moves_or_fires(m: &Mech) -> bool {
    m.infantry().is_some_and(|d| !d.suits && d.walk == 0)
}

pub fn walk_mp(m: &Mech, d: &InfantryData) -> i64 {
    if let Some(c) = d.craft.filter(|c| c.on) {
        return c.mp;
    }
    if d.pieces.iter().any(|p| p.artillery && manned(m, p.item)) {
        return 1; // (TO:AUE p.123)
    }
    if d.packs {
        return (d.walk - match d.weight { 0 | 1 => 0, 2 => 3, _ => 2 }).max(1); // weapon packs (TO:AUE p.99)
    }
    d.walk.max(1)
}

/// A Mechanical Jump Booster does nothing for a jump down: the squad lands as after a fall (TO:AUE p.98), 1 point a trooper for every two
/// levels or part of them, a fall being two levels or more (TW pp.151-152).
pub fn booster_fall(b: &mut Battle, u: UnitId, from: &str) {
    let m = &b.units[u];
    if m.move_mode != "Jump" || !m.infantry().is_some_and(|d| d.mech_jump) || b.is_destroyed(u) {
        return;
    }
    let level = |h: &str| b.board.hexes.get(h).map(|x| x.level);
    let Some(down) = level(from).zip(b.units[u].hex.as_deref().and_then(level)).map(|(a, z)| a - z).filter(|d| *d >= 2) else { return };
    let points = (down + 1) / 2;
    b.log(format!("  [Movement] {} jumps down {} levels, which its mechanical boosters do not soften: it falls, {} a trooper (TO:AUE p.98; TW p.151).", b.units[u].name_of(), down, points));
    crate::infantry_fire::blast(b, u, points);
}

/// The most pop-up mines the squad can send up at once: one a trooper still in action, while it has them.
pub fn mines_ready(m: &Mech, g: &Gun) -> i64 {
    firing(m, g).min(g.shots.unwrap_or(0))
}

/// Suits with missile launchers on the body cannot jump or climb a 'Mech until the launchers are empty or jettisoned (TW p.214, TM p.254).
pub fn may_jump(d: &InfantryData) -> bool {
    !d.packs && (!d.burdened || d.guns.iter().filter(|g| d.drop.contains(&g.item)).all(|g| g.shots.is_none_or(|n| n <= 0)) && d.tools.iter().all(|t| t.shots.is_none_or(|n| n <= 0)))
}

/// Does the squad still carry missiles it may drop?
pub fn may_jettison(m: &Mech) -> bool {
    m.infantry().is_some_and(|d| d.guns.iter().any(|g| d.drop.contains(&g.item) && g.shots.is_none_or(|n| n > 0)))
}

/// The player may announce it at any time (TW p.214): the launchers on the body go, with what is in them. The bots never do (they fire them empty).
pub fn jettison(b: &mut Battle, u: UnitId) {
    if !may_jettison(&b.units[u]) {
        return;
    }
    let d = b.units[u].infantry_mut().unwrap();
    for g in d.guns.iter_mut().filter(|g| d.drop.contains(&g.item)) {
        g.shots = Some(0);
    }
    b.log(format!("  {} jettisons its missile launchers (TW p.214).", b.units[u].name_of()));
}

/// Can this piece of ordinary equipment still be used (somebody who carries it is alive, and it has a round)? True for anything that is none.
pub fn tool_works(m: &Mech, t: &Tool) -> bool {
    t.shots.is_none_or(|n| n > 0) && t.carriers.iter().any(|c| suit_alive(m, *c))
}

/// Marks a round of a compact Narc: `ammo::take`. None: not such an item.
pub fn spend_tool(m: &mut Mech, w: ItemId) -> Option<String> {
    let t = m.infantry_mut()?.tools.iter_mut().find(|t| t.item == w)?;
    let n = t.shots.as_mut()?;
    *n -= 1;
    Some(format!("{} pods left", n))
}

/// The weapon packs go, with what is in them, in the End Phase (TO:AUE p.99). A bot's squad drops them once an enemy is near enough to be climbed
/// next turn, or when everything in them is lost.
pub fn end_packs(b: &mut Battle, u: UnitId) {
    let m = &b.units[u];
    if !m.infantry().is_some_and(|d| d.packs && d.aboard.is_none()) {
        return;
    }
    let Some(here) = m.hex.as_deref().and_then(|h| crate::hex_geometry::parse_hex_label(h).ok()) else { return };
    if b.is_destroyed(u) {
        return;
    }
    let d = b.units[u].infantry().unwrap();
    let left = d.guns.iter().any(|g| g.pack && firing(&b.units[u], g) > 0 && g.shots.is_none_or(|n| n > 0));
    let reach = b.units[u].base_jump_mp.max(d.walk);
    let climbs = d.anti_mech && !d.burdened;
    let near = climbs && crate::forces::enemies_of(b, u).into_iter().any(|e| {
        let m = &b.units[e];
        m.infantry().is_none() && !m.destroyed && m.airborne().is_none() && m.hex.as_deref().and_then(|h| crate::hex_geometry::parse_hex_label(h).ok()).is_some_and(|xy| crate::los::hex_distance(here, xy) <= reach)
    });
    if left && !near {
        return;
    }
    let d = b.units[u].infantry_mut().unwrap();
    d.packs = false;
    for g in d.guns.iter_mut().filter(|g| g.pack) {
        g.shots = Some(0);
    }
    b.log(format!("  [End] {} drops its weapon packs and what is in them: it has its full movement again (TO:AUE p.99).", b.units[u].name_of()));
}

// ---- movement --------------------------------------------------------------------------------------------------------
pub fn ground_limit(d: &InfantryData) -> GroundLimit {
    if let Some(limit) = crate::craft::ground_limit(d) {
        return limit;
    }
    GroundLimit { value: 1, mover: Mover::Foot(d.mechanized, true), ..terrain_rules::max_level_change(false, false) }
}

/// MP to walk from one hex into the next, or None (TW pp.52, 214). Men on foot and battle armor go anywhere but water of Depth 1 or more and pay nothing
/// for facing; a mechanized platoon follows its vehicles' terrain. Nobody walks into fire or liquid magma.
pub fn step_cost(from: Option<&Hex>, to: &Hex, limit: GroundLimit, vehicles: Option<Motive>) -> Option<i64> {
    if to.features.has("fire") {
        return None;
    }
    if let Some(motive) = vehicles {
        return crate::vehicle_move::step_cost(from, to, limit, motive, Default::default(), false);
    }
    if to.impassable || to.building || from.is_some_and(|f| f.building) || (limit.paved_only && !terrain_rules::is_paved(to)) {
        return None;
    }
    let base = |h: &Hex| crate::los::Rides::Surface.base(h);
    let change = from.map_or(0, |f| (base(to) - base(f)).abs());
    if change > limit.value {
        return None;
    }
    let paved = from.is_some_and(terrain_rules::is_paved) && terrain_rules::is_paved(to) || to.interior; // (TW p.168: 1 MP into any building)
    Some(1 + if paved { 0 } else { ground_cost(to)? } + crate::vehicle_move::LEVEL_COST * change)
}

/// What the ground adds for men on foot, None where they cannot go.
fn ground_cost(to: &Hex) -> Option<i64> {
    let f = &to.features;
    if to.depth.unwrap_or(0) >= 1 || terrain_rules::magma_state(f) == Some(terrain_rules::MAGMA_LIQUID) {
        return None;
    }
    let one = |n: &str| i64::from(f.has(n));
    // light woods cost them nothing more, denser growth 1 a step (TW p.52)
    let woods = f.first_param("woods").and_then(|p| p.parse::<i64>().ok()).unwrap_or(0).max(f.first_param("jungle").and_then(|p| p.parse::<i64>().ok()).map_or(0, |n| n + 1));
    Some((woods - 1).max(0) + one("rough") + one("rubble") + one("mud") + one("swamp") + one("snow"))
}

/// May it land from a jump here, or be set down here?
pub fn may_stand(d: &InfantryData, to: &Hex) -> bool {
    let swims = d.craft.is_some_and(|c| c.water) && to.depth.unwrap_or(0) >= 1;
    if d.craft.is_some() && (swims || d.mechanized.is_some()) {
        return swims && !to.impassable;
    }
    !to.impassable && !to.features.has("fire") && match d.mechanized { Some(m) => crate::vehicle_move::terrain_cost(to, m, Default::default()).is_some(), None => ground_cost(to).is_some() }
}

// ---- losses ----------------------------------------------------------------------------------------------------------
fn note_hit(b: &mut Battle, u: UnitId, loc: &str, points: i64, kind: DamageType) {
    if b.log.ev.on && points > 0 {
        let mut e = b.ev("HIT").unit(u).loc(loc).sub(&kind.name().to_lowercase()).dmg(points as f64);
        if let Some((a, w)) = b.log.ev.actor.clone() {
            e = e.other(a).what(&w);
        }
        e.emit(b);
    }
}

/// Strikes `n` troopers off a conventional platoon.
pub fn lose(b: &mut Battle, u: UnitId, n: i64, kind: DamageType) {
    let had = alive(&b.units[u]);
    let gone = n.min(had).max(0);
    let served: Vec<ItemId> = b.units[u].infantry().map_or(Vec::new(), |d| d.pieces.iter().map(|p| p.item).filter(|w| manned(&b.units[u], *w)).collect());
    note_hit(b, u, PLATOON, gone, kind);
    let l = b.units[u].locations.get_mut(PLATOON).unwrap();
    l.structure = Num::I(had - gone);
    l.destroyed = had == gone;
    let nm = b.units[u].name_of();
    b.log(format!("      {} loses {} trooper{}: {} left.", nm, gone, if gone == 1 { "" } else { "s" }, had - gone));
    if had > gone {
        let lost: Vec<ItemId> = served.into_iter().filter(|w| !manned(&b.units[u], *w)).collect();
        for w in lost {
            let (gun, crew) = (b.units[u].items[w].name.clone(), piece(&b.units[u], w).map_or(0, |p| p.crew));
            let nm = b.units[u].name_of().to_string();
            b.log(format!("      {}'s {} has lost its crew of {} and is out of the battle (TO:AUE p.123).", nm, gun, crew));
        }
    }
    b.is_destroyed(u);
}

/// Damage to one suit; what is over is lost (TW p.219).
pub fn hurt_suit(b: &mut Battle, u: UnitId, t: usize, points: i64, kind: DamageType) {
    let loc = suit_name(t);
    let armor = b.units[u].armor_type.get(&loc).copied().unwrap_or(ArmorType::Standard);
    let had = b.units[u].locations[&loc].armor;
    let armor = if crate::armor_rules::ignores_armor_type(kind) { ArmorType::Standard } else { armor };
    let mut felt = crate::armor_rules::effective_damage(armor, kind, Num::I(points), had).f() as i64;
    if armor != ArmorType::Standard && points > 0 {
        felt = felt.max(1);
    }
    note_hit(b, u, &loc, felt, kind);
    let l = b.units[u].locations.get_mut(&loc).unwrap();
    let left = l.armor.f() as i64 + 1 - felt;
    let line = if left <= 0 {
        l.armor = Num::I(0);
        l.structure = Num::I(0);
        l.destroyed = true;
        format!("      {} takes {} damage: killed.", loc, felt)
    } else {
        l.armor = Num::I(left - 1);
        format!("      {} takes {} damage: {} armor left.", loc, felt, left - 1)
    };
    b.log(line);
    if let Some(d) = b.units[u].infantry_mut().filter(|_| left <= 0) {
        // its Narc pods are lost with it, and burden nobody any more
        d.tools.iter_mut().filter(|x| x.shots.is_some() && x.carriers == [t]).for_each(|x| x.shots = Some(0));
    }
    b.is_destroyed(u);
}

/// The end-of-turn line of an infantry unit.
pub fn status(b: &mut Battle, u: UnitId) -> String {
    let gone = b.is_destroyed(u);
    let m = &b.units[u];
    let d = m.infantry().expect("infantry");
    let shots: Vec<String> = d.guns.iter().filter_map(|g| g.shots.map(|n| format!("{} {}", m.items[g.item].name, n))).collect();
    let shots: Vec<String> = shots.into_iter().chain(d.tools.iter().filter_map(|t| t.shots.map(|n| format!("{} {}", m.items[t.item].name, n)))).collect();
    let served = if d.pieces.is_empty() { String::new() } else { format!(" serving {}/{} field pieces", d.pieces.iter().filter(|p| manned(m, p.item)).count(), d.pieces.len()) };
    let armor = if d.suits { format!(" armor {}", m.locations.values().map(|l| if l.destroyed { "dead".to_string() } else { l.armor.py_str() }).collect::<Vec<_>>().join("/")) } else { String::new() };
    let place = match d.craft {
        Some(c) if c.aloft().is_some() => format!(" at elevation {}", c.at.unwrap()),
        Some(c) if c.depth().is_some_and(|x| x > 0) => format!(" under water, Depth {}", c.at.unwrap()),
        _ => String::new(),
    };
    format!("{} @ {}: {}/{} troopers{}{}{}{}{}", m.name_of(), m.hex.as_deref().unwrap_or("-"), alive(m), d.strength, place, served, armor, if shots.is_empty() { String::new() } else { format!(" shots: {}", shots.join(", ")) }, if gone { " [DESTROYED]" } else { "" })
}
