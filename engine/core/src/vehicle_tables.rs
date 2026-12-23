//! The ground Combat Vehicle tables (TW pp.193-194), read in one place. Results are named here in our own words; the page has the rest.

/// What else a hit-location roll brings besides the location.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Extra {
    None,
    /// one roll on the critical table's column for the location struck
    Critical,
    /// one roll on the Motive System Damage Table
    Motive,
}

/// Where a roll lands, before the side struck and a missing turret are worked in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spot {
    /// the side the attack came from
    Struck,
    Front,
    Rear,
    Right,
    Left,
    Turret,
}

const FRONT: [(Spot, Extra); 11] = [
    (Spot::Struck, Extra::Critical), (Spot::Struck, Extra::Motive), (Spot::Struck, Extra::Motive), (Spot::Right, Extra::Motive), (Spot::Struck, Extra::None),
    (Spot::Struck, Extra::None), (Spot::Struck, Extra::None), (Spot::Left, Extra::Motive), (Spot::Turret, Extra::None), (Spot::Turret, Extra::None), (Spot::Turret, Extra::Critical),
];
const REAR: [(Spot, Extra); 11] = [
    (Spot::Struck, Extra::Critical), (Spot::Struck, Extra::Motive), (Spot::Struck, Extra::Motive), (Spot::Left, Extra::Motive), (Spot::Struck, Extra::None),
    (Spot::Struck, Extra::None), (Spot::Struck, Extra::None), (Spot::Right, Extra::Motive), (Spot::Turret, Extra::None), (Spot::Turret, Extra::None), (Spot::Turret, Extra::Critical),
];
const SIDE: [(Spot, Extra); 11] = [
    (Spot::Struck, Extra::Critical), (Spot::Struck, Extra::Motive), (Spot::Struck, Extra::Motive), (Spot::Front, Extra::Motive), (Spot::Struck, Extra::None),
    (Spot::Struck, Extra::None), (Spot::Struck, Extra::Critical), (Spot::Rear, Extra::Motive), (Spot::Turret, Extra::None), (Spot::Turret, Extra::None), (Spot::Turret, Extra::Critical),
];

/// Large ground vehicles (TW p.206; the same table for superheavy combat vehicles, TO:AUE p.210). `Right` here is the front right of a frontal attack
/// (MegaMek's choice of the two), `Left` the rear left of one from behind.
const LARGE_FRONT: [(Spot, Extra); 11] = [
    (Spot::Struck, Extra::Critical), (Spot::Right, Extra::Motive), (Spot::Struck, Extra::Motive), (Spot::Struck, Extra::Motive), (Spot::Struck, Extra::None),
    (Spot::Struck, Extra::None), (Spot::Struck, Extra::None), (Spot::Struck, Extra::Motive), (Spot::Turret, Extra::None), (Spot::Turret, Extra::None), (Spot::Turret, Extra::Critical),
];
const LARGE_REAR: [(Spot, Extra); 11] = [
    (Spot::Struck, Extra::Critical), (Spot::Left, Extra::Motive), (Spot::Struck, Extra::Motive), (Spot::Struck, Extra::Motive), (Spot::Struck, Extra::None),
    (Spot::Struck, Extra::None), (Spot::Struck, Extra::None), (Spot::Struck, Extra::Motive), (Spot::Turret, Extra::None), (Spot::Turret, Extra::None), (Spot::Turret, Extra::Critical),
];
const LARGE_FRONT_SIDE: [(Spot, Extra); 11] = [
    (Spot::Struck, Extra::Critical), (Spot::Front, Extra::Motive), (Spot::Struck, Extra::Motive), (Spot::Struck, Extra::None), (Spot::Struck, Extra::None),
    (Spot::Struck, Extra::None), (Spot::Struck, Extra::Critical), (Spot::Struck, Extra::Motive), (Spot::Turret, Extra::None), (Spot::Turret, Extra::None), (Spot::Turret, Extra::Critical),
];
const LARGE_REAR_SIDE: [(Spot, Extra); 11] = [
    (Spot::Struck, Extra::Critical), (Spot::Rear, Extra::Motive), (Spot::Struck, Extra::Motive), (Spot::Struck, Extra::None), (Spot::Struck, Extra::None),
    (Spot::Struck, Extra::None), (Spot::Struck, Extra::Critical), (Spot::Struck, Extra::Motive), (Spot::Turret, Extra::None), (Spot::Turret, Extra::None), (Spot::Turret, Extra::Critical),
];

/// A large ground vehicle's hit location (TW p.206). Its flanks are struck "front left", "rear left" and so on; a plain "left" is the front half.
fn large_hit(roll: i64, side: &str, has_turret: bool) -> Result<(&'static str, Extra), String> {
    let (table, struck) = match side {
        "front" => (&LARGE_FRONT, "Front"),
        "rear" => (&LARGE_REAR, "Rear"),
        "front left" | "left" => (&LARGE_FRONT_SIDE, "Front Left"),
        "front right" | "right" => (&LARGE_FRONT_SIDE, "Front Right"),
        "rear left" => (&LARGE_REAR_SIDE, "Rear Left"),
        "rear right" => (&LARGE_REAR_SIDE, "Rear Right"),
        _ => return Err(format!("no large vehicle hit column for the side {:?}", side)),
    };
    let (spot, extra) = *usize::try_from(roll - 2).ok().and_then(|i| table.get(i)).ok_or_else(|| format!("no vehicle hit location for a roll of {}", roll))?;
    let loc = match spot {
        Spot::Front => "Front",
        Spot::Rear => "Rear",
        Spot::Right => "Front Right",
        Spot::Left => "Rear Left",
        Spot::Turret if has_turret => "Turret",
        Spot::Struck | Spot::Turret => struck,
    };
    Ok((loc, extra))
}

/// The location name for an attack side ("front" / "rear" / "left" / "right").
pub fn location_of_side(side: &str) -> Option<&'static str> {
    match side {
        "front" => Some("Front"),
        "rear" => Some("Rear"),
        "left" => Some("Left"),
        "right" => Some("Right"),
        _ => None,
    }
}

/// TW p.193, the Ground Combat Vehicle Hit Location Table: (location, extra) for a 2D6 roll and the side struck. A turret result on a vehicle
/// without one strikes the side attacked, and keeps its critical roll. "Turret" stands for either turret of two (the caller rolls which).
pub fn ground_hit(roll: i64, side: &str, has_turret: bool) -> Result<(&'static str, Extra), String> {
    let struck = location_of_side(side).ok_or_else(|| format!("no vehicle hit column for the side {:?}", side))?;
    let table = match side {
        "front" => &FRONT,
        "rear" => &REAR,
        _ => &SIDE,
    };
    let (spot, extra) = *usize::try_from(roll - 2).ok().and_then(|i| table.get(i)).ok_or_else(|| format!("no vehicle hit location for a roll of {}", roll))?;
    let loc = match spot {
        Spot::Struck => struck,
        Spot::Front => "Front",
        Spot::Rear => "Rear",
        Spot::Right => "Right",
        Spot::Left => "Left",
        Spot::Turret if has_turret => "Turret",
        Spot::Turret => struck,
    };
    Ok((loc, extra))
}

/// TW p.196, the VTOL hit location table, for `hit`. A dagger there (a rotor hit costs a Cruising MP, p.197) comes with every rotor hit, so it is not an
/// `Extra`. A VTOL with a turret is hit there on a 4 (MegaMek, `VTOL.rollHitLocation`; the book has no such craft on this table).
fn vtol_hit(roll: i64, side: &str, has_turret: bool) -> Result<(&'static str, Extra), String> {
    let struck = location_of_side(side).ok_or_else(|| format!("no VTOL hit column for the side {:?}", side))?;
    let across = matches!(side, "left" | "right");
    Ok(match roll {
        2 => (struck, Extra::Critical),
        4 if has_turret => ("Turret", Extra::None),
        3 | 4 | 10 | 11 => (ROTOR, Extra::None),
        5 => (if across { "Front" } else if side == "rear" { "Left" } else { "Right" }, Extra::None),
        6 | 7 => (struck, Extra::None),
        8 => (struck, if across { Extra::Critical } else { Extra::None }),
        9 => (if across { "Rear" } else if side == "rear" { "Right" } else { "Left" }, Extra::None),
        12 => (ROTOR, Extra::Critical),
        _ => return Err(format!("no VTOL hit location for a roll of {}", roll)),
    })
}

/// The rotor's location name.
pub const ROTOR: &str = "Rotor";

/// Where a 2D6 roll lands on this vehicle, struck on `side`: its own table (TW pp.193, 196, 206).
pub fn hit(v: &crate::unit_kind::VehicleData, roll: i64, side: &str) -> Result<(&'static str, Extra), String> {
    let turret = !v.turrets.is_empty();
    if v.motive.rotor() {
        vtol_hit(roll, side, turret)
    } else if v.large {
        large_hit(roll, side, turret)
    } else {
        ground_hit(roll, side, turret)
    }
}

/// What a rotor hit is worth beside an ordinary one: a grouping does a tenth of its damage there, rounded up (TW p.197), a fifth for the usual five.
const ROTOR_SHARE: f64 = 0.2;

/// [(location, the share of damage from `side` that lands there)] over the 2D6 table, roll by roll: what the bots price a shot by. Two turrets share
/// the turret's rolls (TO:AUE p.159).
pub fn spread(v: &crate::unit_kind::VehicleData, side: &str) -> Vec<(&'static str, f64)> {
    if v.six_sided() && matches!(side, "left" | "right") {
        // the bots know four directions: half of what comes from a flank strikes its front half
        let halves: [&str; 2] = if side == "left" { ["front left", "rear left"] } else { ["front right", "rear right"] };
        return halves.iter().flat_map(|s| spread(v, s)).map(|(l, p)| (l, p / 2.0)).collect();
    }
    let mut out = Vec::with_capacity(14);
    for roll in 2..=12i64 {
        let p = (6 - (roll - 7).abs()) as f64 / 36.0;
        let (loc, _) = hit(v, roll, side).unwrap_or_else(|e| panic!("{}", e));
        if loc == "Turret" && v.turrets.len() > 1 {
            out.push(("Front Turret", p / 2.0));
            out.push((loc, p / 2.0));
        } else {
            out.push((loc, if loc == ROTOR { p * ROTOR_SHARE } else { p }));
        }
    }
    out
}

/// TW p.193, the Motive System Damage Table: 0 none, 1 minor, 2 moderate, 3 heavy, 4 major.
pub fn motive_row(total: i64) -> i64 {
    match total {
        i64::MIN..=5 => 0,
        6 | 7 => 1,
        8 | 9 => 2,
        10 | 11 => 3,
        _ => 4,
    }
}

/// The motive roll's modifier for where the hit came from (TW p.193).
pub fn motive_side_modifier(side: &str) -> i64 {
    match side {
        "rear" => 1,
        "left" | "right" | "front left" | "front right" | "rear left" | "rear right" => 2,
        _ => 0,
    }
}

/// The results of the Ground Combat Vehicle Critical Hits Table (TW p.194; effects pp.194-196).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Crit {
    Driver,
    Commander,
    CrewStunned,
    CrewKilled,
    Sensors,
    Stabilizer,
    WeaponMalfunction,
    WeaponDestroyed,
    CargoInfantry,
    Engine,
    FuelTank,
    Ammunition,
    TurretJam,
    TurretLocks,
    TurretBlownOff,
    // a VTOL's own (TW pp.196-198)
    Pilot,
    CoPilot,
    EngineDamage,
    RotorDamage,
    FlightStabilizer,
    RotorsDestroyed,
}

impl Crit {
    pub fn name(&self) -> &'static str {
        match self {
            Crit::Driver => "Driver Hit",
            Crit::Commander => "Commander Hit",
            Crit::CrewStunned => "Crew Stunned",
            Crit::CrewKilled => "Crew Killed",
            Crit::Sensors => "Sensors",
            Crit::Stabilizer => "Stabilizer",
            Crit::WeaponMalfunction => "Weapon Malfunction",
            Crit::WeaponDestroyed => "Weapon Destroyed",
            Crit::CargoInfantry => "Cargo/Infantry Hit",
            Crit::Engine => "Engine Hit",
            Crit::FuelTank => "Fuel Tank",
            Crit::Ammunition => "Ammunition",
            Crit::TurretJam => "Turret Jam",
            Crit::TurretLocks => "Turret Locks",
            Crit::TurretBlownOff => "Turret Blown Off",
            Crit::Pilot => "Pilot Hit",
            Crit::CoPilot => "Co-Pilot Hit",
            Crit::EngineDamage => "Engine Damage",
            Crit::RotorDamage => "Rotor Damage",
            Crit::FlightStabilizer => "Flight Stabilizer Hit",
            Crit::RotorsDestroyed => "Rotors Destroyed",
        }
    }
}

/// The critical column for a location, rows 6 to 12 (2 to 5 are no critical hit). None for a name that is not a vehicle's.
pub fn crit_column(location: &str) -> Option<[Crit; 7]> {
    match location {
        "Front" => Some([Crit::Driver, Crit::WeaponMalfunction, Crit::Stabilizer, Crit::Sensors, Crit::Commander, Crit::WeaponDestroyed, Crit::CrewKilled]),
        "Left" | "Right" | "Front Left" | "Front Right" | "Rear Left" | "Rear Right" => Some([Crit::CargoInfantry, Crit::WeaponMalfunction, Crit::CrewStunned, Crit::Stabilizer, Crit::WeaponDestroyed, Crit::Engine, Crit::FuelTank]),
        "Rear" => Some([Crit::WeaponMalfunction, Crit::CargoInfantry, Crit::Stabilizer, Crit::WeaponDestroyed, Crit::Engine, Crit::Ammunition, Crit::FuelTank]),
        "Turret" | "Front Turret" => Some([Crit::Stabilizer, Crit::TurretJam, Crit::WeaponMalfunction, Crit::TurretLocks, Crit::WeaponDestroyed, Crit::Ammunition, Crit::TurretBlownOff]),
        _ => None,
    }
}

/// `crit_column` for a VTOL (TW p.196). Its rare turret uses the ground vehicles' column.
pub fn vtol_crit_column(location: &str) -> Option<[Crit; 7]> {
    match location {
        "Front" => Some([Crit::CoPilot, Crit::WeaponMalfunction, Crit::Stabilizer, Crit::Sensors, Crit::Pilot, Crit::WeaponDestroyed, Crit::CrewKilled]),
        "Left" | "Right" => Some([Crit::WeaponMalfunction, Crit::CargoInfantry, Crit::Stabilizer, Crit::WeaponDestroyed, Crit::EngineDamage, Crit::Ammunition, Crit::FuelTank]),
        "Rear" => Some([Crit::CargoInfantry, Crit::WeaponMalfunction, Crit::Stabilizer, Crit::WeaponDestroyed, Crit::Sensors, Crit::EngineDamage, Crit::FuelTank]),
        ROTOR => Some([Crit::RotorDamage, Crit::RotorDamage, Crit::RotorDamage, Crit::FlightStabilizer, Crit::FlightStabilizer, Crit::RotorsDestroyed, Crit::RotorsDestroyed]),
        _ => crit_column(location),
    }
}
