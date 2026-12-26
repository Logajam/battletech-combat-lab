// Split fire: one 'Mech, several targets in a turn (session 30; the owner, 2026-11-20: "split fire yes. Completeness and the
// wiring in place for when our bots expand their minds"). Rust only: the Python answer key is frozen.
//
// THE RULE (Core p.64, Multiple Targets Modifier): a 'Mech may engage as many targets as it has weapons. One is the
// primary target; if any declared target is in the forward arc (after the torso twist), the primary must be one of
// those. Every other target is a secondary target: +1 to every ranged attack on it. A 'Mech has one primary target a turn
// even with two forward arcs (a twist with leg weapons). A 'Mech with active stealth armor cannot be attacked as a
// secondary target (p.64, p.202). (A dedicated gunnery officer may take three primaries, p.? appendices - not built: no
// crew rules here.)
//
// HOW IT RUNS HERE. Attacks are declared unit by unit and rolled as declared (attack_resolution). A unit first declares
// on its primary target as before (its bot's `target_of`), which also fixes its torso twist / arm flip for the turn;
// then each secondary target in turn, with the weapons not yet used, the twist already chosen, the heat already
// committed counted, and +1. Every DeclaredAttack carries its own target, so anti-missile fire and damage go to the
// right 'Mech.
//
// WHO SPLITS FIRE: a bot decision. STUB_SPLIT_FIRE (default "never"). MegaMek's Princess and CASPAR fire an ordinary
// 'Mech at ONE target (their MultiTargetFireControl is only for Multi-Tasker / dedicated gunner crews and the Multi-Trac
// quirk, none of which this engine has), so "never" is also their faithful behaviour. Gladiator / Hydra do not know how
// to split fire yet (the owner, 2026-11-20: "stub markers for features Gladiator and Hydra don't know how to do or use yet").
use crate::battle::{Battle, UnitId};
use crate::equipment::ItemId;

/// The +1 on every ranged attack on a secondary target (p.64).
pub const SECONDARY_MODIFIER: i64 = 1;

/// What a declaration is aimed at: a unit, or a hex (a person's attack on a hex, hex_attack.rs; Core p.56: "a hex" is a target).
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Aim {
    Unit(UnitId),
    Hex(String),
}

impl Aim {
    pub fn unit(&self) -> Option<UnitId> {
        match self {
            Aim::Unit(u) => Some(*u),
            Aim::Hex(_) => None,
        }
    }
}

/// One attacker's declarations so far this Ranged Attack Phase.
#[derive(Clone, Debug, PartialEq)]
pub struct SplitState {
    pub attacker: UnitId,
    /// the primary target: a unit, or a hex
    pub primary: Aim,
    /// weapons already declared this phase (not available against another target)
    pub used: Vec<ItemId>,
    /// weapon heat already committed this phase
    pub heat: i64,
    /// targets declared after the primary one
    pub more: i64,
    /// field guns: the facings (bit per hexside) whose arc holds every target they have fired at (TO:AUE p.123)
    pub gun_arcs: u8,
}

pub fn state_of(b: &Battle, attacker: UnitId) -> Option<&SplitState> {
    b.split_fire.iter().find(|s| s.attacker == attacker)
}

/// Is `target` a secondary target of `attacker` (it has declared on another primary this phase)?
pub fn is_secondary(b: &Battle, attacker: UnitId, target: UnitId) -> bool {
    state_of(b, attacker).is_some_and(|s| s.primary != Aim::Unit(target))
}

/// A declaration was made: the first one names the primary target; every one adds its weapons and heat.
pub fn record(b: &mut Battle, attacker: UnitId, target: UnitId, weapons: &[ItemId], heat: i64) {
    record_aim(b, attacker, Aim::Unit(target), weapons, heat)
}

/// `record` for any target, a hex included.
pub fn record_aim(b: &mut Battle, attacker: UnitId, target: Aim, weapons: &[ItemId], heat: i64) {
    let gun_arcs = turn_guns(b, attacker, &target, weapons);
    if let Some(s) = b.split_fire.iter_mut().find(|s| s.attacker == attacker) {
        s.used.extend_from_slice(weapons);
        s.heat += heat;
        s.more += 1;
        s.gun_arcs &= gun_arcs;
        return;
    }
    b.split_fire.push(SplitState { attacker, primary: target, used: weapons.to_vec(), heat, more: 0, gun_arcs });
}

pub const ALL_ARCS: u8 = 0b11_1111;

/// The facings whose forward arc holds `target`, when field guns are among `weapons` (else all). The platoon's guns are turned to one of those that
/// also hold what they have fired at already, the nearest to the platoon's own facing: they turn like a vehicle's turret and stay so until the
/// End Phase (Core p.61, TW p.99, TO:AUE p.123).
fn turn_guns(b: &mut Battle, attacker: UnitId, target: &Aim, weapons: &[ItemId]) -> u8 {
    let m = &b.units[attacker];
    if !weapons.iter().any(|w| crate::infantry::piece(m, *w).is_some_and(|p| !p.artillery)) {
        return ALL_ARCS;
    }
    let hex = match target {
        Aim::Unit(t) => b.units[*t].hex.as_deref(),
        Aim::Hex(h) => Some(h.as_str()),
    };
    let arcs = gun_arcs(m.hex.as_deref(), hex);
    let so_far = state_of(b, attacker).map_or(ALL_ARCS, |s| s.gun_arcs) & arcs;
    let own = crate::hex_geometry::compass_to_facing(&m.facing).unwrap_or(0);
    let to = [0, 1, -1, 2, -2, 3].iter().map(|o| (own + o).rem_euclid(6)).find(|f| so_far & (1 << f) != 0);
    if let Some(d) = b.units[attacker].infantry_mut() {
        d.gun_facing = to;
    }
    arcs
}

/// The facings whose forward arc, from hex `from`, holds hex `to`.
pub fn gun_arcs(from: Option<&str>, to: Option<&str>) -> u8 {
    let at = |h: Option<&str>| h.and_then(|h| crate::hex_geometry::parse_hex_label(h).ok());
    let (Some(a), Some(t)) = (at(from), at(to)) else { return ALL_ARCS };
    let arcs = crate::arcs::arcs_between(a, t);
    (0..6).filter(|f| arcs[*f] == crate::arcs::FORWARD).fold(0, |m, f| m | 1 << f)
}

/// The modifier for this secondary target. Field guns fire at several without it (TO:AUE p.123), and nothing else of their platoon fires beside
/// them; a large support vehicle pays nothing (TW p.206; the owner, 2026-12-22, exception d).
pub fn modifier(b: &Battle, attacker: UnitId) -> i64 {
    let guns = state_of(b, attacker).is_some_and(|s| s.used.iter().any(|w| crate::infantry::piece(&b.units[attacker], *w).is_some()));
    let gunner = state_of(b, attacker).is_some_and(|s| s.more < crate::convert::free_targets(&b.units[attacker])); // (IO p.133)
    if guns || gunner || b.units[attacker].vehicle().is_some_and(|v| v.large_support()) { 0 } else { SECONDARY_MODIFIER }
}

/// Is the target in the attacker's forward arc as it stands now (after its declared twist), torso or forward legs?
pub fn in_forward_arc(b: &Battle, attacker: UnitId, target: UnitId) -> bool {
    let (Some(a), Some(t)) = (b.units[attacker].hex.as_deref(), b.units[target].hex.as_deref()) else { return false };
    let (Ok(a), Ok(t)) = (crate::hex_geometry::parse_hex_label(a), crate::hex_geometry::parse_hex_label(t)) else { return false };
    let m = &b.units[attacker];
    let facing = crate::hex_geometry::compass_to_facing(&m.facing).unwrap();
    let key = crate::arcs::key_for(&crate::arcs::arcs_between(a, t), facing, &crate::arcs::current_action(m), &crate::arcs::leg_offsets(m));
    key.torso_arc == crate::arcs::FORWARD || !key.legs_forward.is_empty()
}

/// Why `target` may not be a secondary target of `attacker` now (p.64), or None.
pub fn refusal(b: &Battle, attacker: UnitId, target: UnitId) -> Option<String> {
    refusal_aim(b, attacker, &Aim::Unit(target))
}

/// Is a target (unit or hex) in the attacker's forward arc now?
pub fn aim_in_forward_arc(b: &Battle, attacker: UnitId, aim: &Aim) -> bool {
    match aim {
        Aim::Unit(t) => in_forward_arc(b, attacker, *t),
        Aim::Hex(h) => crate::hex_attack::in_forward_arc(b, attacker, h),
    }
}

/// `refusal` for any target, a hex included.
pub fn refusal_aim(b: &Battle, attacker: UnitId, target: &Aim) -> Option<String> {
    let s = state_of(b, attacker)?;
    if let Aim::Unit(t) = target {
        if crate::equipment_systems::active_stealth(&b.units[*t]).contains(&"stealth_armor") {
            return Some("its active stealth armor means it can't be a secondary target".to_string());
        }
    }
    if aim_in_forward_arc(b, attacker, target) && !aim_in_forward_arc(b, attacker, &s.primary) {
        return Some("it is in the forward arc and the primary target is not: the primary must be a forward-arc target".to_string());
    }
    None
}
