//! C3 REMOTE SENSOR LAUNCHER (C3RS; Tactical Operations: Advanced Units & Equipment p.111; the owner, 2026-12-10: "continue work on the C3 remote
//! sensor launcher (It hooks into its own network if there is space. If there is more than one network with space, we'll have to pull up the
//! choice window I hate so much.)").
//!
//! THE RULES (p.111): the launcher works as a standard Narc launcher that may only target a HEX. A hit places a remote C3 sensor pod in the hex;
//! it switches on the NEXT turn and acts as a stationary C3 SLAVE of the network the player named BEFORE the attack (never changed after).
//! It cannot take a network past its size limits (Core pp.198-199, here `c3::illegal_links`' limits). A launch that misses, or a to-hit roll of 2,
//! destroys the pod. A deployed sensor is destroyed when a weapon able to do more than 2 damage hits the sensor itself (a margin of success of 2 for its small
//! size, the usual terrain, -4 immobile). A critical to the launcher's "ammo" does 2 damage for each unfired pod. Incompatible with C3i.
//! The sensor "functions for only 3 full turns after the turn in which it is launched" (WORKS_TURNS); one deployed into a full network has no effect.
//!
//! HOW IT RUNS HERE. The launcher is a hex-only weapon (`is_launcher`): the unit-target lists leave it out (attack_resolution `unavailable`). At a hex
//! it offers one ROUND per network it may join (`candidates`: every team network with room, its own first). One round is automatic; several
//! rounds show as the weapon grid's mode button (the choice is the weapon's munition, as for any munition choice),
//! so the "which network" question is the grid's own and no window opens for the common case. The pods are the ISC3Sensors bins: 4 pods a ton, a slot a ton (the owner). A bot never targets a hex, so no bot fires it.
//! A sensor links like a Slave in `c3::best`: its distance to the target and its line of sight count when the network's Master is working; hostile
//! ECM over the sensor or the Master degrades it as for a Slave.
use crate::battle::{Battle, UnitId};
use crate::c3;
use crate::equipment::ItemId;

/// "Works 3 full turns after the launch turn": the turns after the launch turn on which the sensor works (TO:AUE p.111 as read for the owner's order).
pub const WORKS_TURNS: i64 = 3;
/// A network may hold at most this many 'Mechs (Core p.198).
const NETWORK_MAX: usize = 12;
/// Damage a sensor-destroying weapon must be able to exceed.
pub const KILL_DAMAGE: i64 = 2;
/// Small-size modifier for attacking a sensor.
pub const SMALL_TARGET: i64 = 2;
/// Damage of the pod-bin explosion per unfired pod.
pub const POD_EXPLOSION: i64 = 2;
/// Pods in one ton of the "ammo" (the owner, 2026-12-10: "It's 4 shots per ton of ammo"); each ISC3Sensors slot is one ton.
pub const PODS_PER_TON: i64 = 4;
/// Margin of success a shot at the hex needs to hit the sensor itself (the owner, 2026-12-10: "I can live with needing a MoS of 2"): the +2 of its
/// small size, read as a margin so the hex's own number stays as it is.
pub const KILL_MARGIN: i64 = 2;

/// One deployed sensor.
#[derive(Clone, Debug)]
pub struct Sensor {
    pub owner: UnitId,
    pub team: Option<String>,
    pub hex: String,
    /// the C3 Master it is a Slave of
    pub master: UnitId,
    /// the turn it was launched on
    pub placed: i64,
}

impl Sensor {
    /// Switches on the turn after the launch and works for WORKS_TURNS turns.
    pub fn works(&self, turn: i64) -> bool {
        turn > self.placed && turn <= self.placed + WORKS_TURNS
    }
    /// Still lying in the hex (a lapsed sensor is gone).
    pub fn deployed(&self, turn: i64) -> bool {
        turn <= self.placed + WORKS_TURNS
    }
}

pub fn is_launcher_name(name: &str) -> bool {
    crate::equipment_systems::norm(name).contains("C3REMOTESENSORLAUNCHER")
}

/// Is weapon `w` of `u` a C3 Remote Sensor Launcher?
pub fn is_launcher(b: &Battle, u: UnitId, w: ItemId) -> bool {
    let it = &b.units[u].items[w];
    is_launcher_name(it.canonical.as_deref().unwrap_or(&it.name))
}

/// The unit's launchers (they cannot fire at a unit: p.111).
pub fn launchers(b: &Battle, u: UnitId) -> Vec<ItemId> {
    crate::damage_resolution::get_weapons(&b.units[u]).into_iter().filter(|&w| is_launcher(b, u, w)).collect()
}

fn turn_of(b: &Battle, u: UnitId) -> i64 {
    b.units[u].turn_number
}

/// Sensors counted against a Master's room now (every deployed one, working or not yet).
fn sensors_of(b: &Battle, master: UnitId, turn: i64) -> usize {
    b.chaff.sensors.iter().filter(|s| s.master == master && s.deployed(turn)).count()
}

/// Has the network run by Master `m` room for one more Slave (Core p.198: a Master controls three Slaves, or up to 3(k-1) with k Master computers;
/// a Master that already controls Masters has none to give unless it carries a second computer; at most 12 in a network)?
pub fn has_room(b: &mut Battle, m: UnitId) -> bool {
    if b.is_destroyed(m) || b.units[m].hex.is_none() || !matches!(c3::kind_of(b, m), Some(c3::Kind::Master { .. })) {
        return false;
    }
    let team = b.units[m].team.clone();
    let name = b.units[m].side_name.clone();
    let kids: Vec<UnitId> = (0..b.units.len()).filter(|&o| b.units[o].team == team && b.units[o].c3_parent.is_some() && b.units[o].c3_parent == name).collect();
    let master_kids = kids.iter().filter(|&&o| matches!(c3::kind_of(b, o), Some(c3::Kind::Master { .. }))).count();
    let computers = c3::master_computers(b, m) as usize;
    if computers < 2 && master_kids > 0 {
        return false;
    }
    let turn = turn_of(b, m);
    let sensors = sensors_of(b, m, turn);
    let slaves = kids.len() - master_kids + sensors;
    let cap = if computers >= 2 { 3 * (computers - 1) } else { 3 };
    slaves < cap && c3::configured_network(b, m).len() + sensors < NETWORK_MAX
}

/// The network `u` is in already, as the Master it hangs from (itself when it is a Master), if that has room.
fn own_anchor(b: &mut Battle, u: UnitId) -> Option<UnitId> {
    let team = b.units[u].team.clone();
    let anchor = match c3::kind_of(b, u) {
        Some(c3::Kind::Master { .. }) => Some(u),
        Some(c3::Kind::Slave { .. }) => b.units[u].c3_parent.clone().and_then(|p| (0..b.units.len()).find(|&o| b.units[o].team == team && b.units[o].side_name.as_deref() == Some(p.as_str()))),
        _ => None,
    };
    anchor.filter(|&m| has_room(b, m))
}

/// The networks a sensor from `u` may be slaved to, as Masters: every network of its team with room, the unit's own first (the owner, 2026-12-10:
/// with more than one the choice is the person's; with one it is automatic). C3i units have none (p.111).
pub fn candidates(b: &mut Battle, u: UnitId) -> Vec<UnitId> {
    let own = own_anchor(b, u);
    let team = b.units[u].team.clone();
    let all: Vec<UnitId> = (0..b.units.len()).filter(|&o| b.units[o].team == team).collect();
    let mut out: Vec<UnitId> = all.into_iter().filter(|&m| has_room(b, m)).collect();
    if let Some(m) = own {
        out.retain(|&x| x != m);
        out.insert(0, m);
    }
    out
}

/// The round name that declares network `m` ("net:<its side name>").
pub fn round_name(b: &Battle, m: UnitId) -> String {
    format!("net:{}", b.units[m].side_name.clone().unwrap_or_default())
}

/// The Master a round name stands for.
pub fn master_of_round(b: &Battle, u: UnitId, round: &str) -> Option<UnitId> {
    let name = round.strip_prefix("net:")?;
    let team = &b.units[u].team;
    (0..b.units.len()).find(|&o| b.units[o].team == *team && b.units[o].side_name.as_deref() == Some(name))
}

/// A launch at a hex (the weapon has just rolled `roll` against its number; `hit` says it made it).
pub fn launch(b: &mut Battle, attacker: UnitId, round: &str, hex: &str, roll: i64, hit: bool) {
    let aname = b.units[attacker].side_name.clone().unwrap_or_default();
    if !hit || roll == 2 {
        b.log(format!("      {}: the sensor pod is destroyed on impact (p.111).", aname));
        return;
    }
    let Some(m) = master_of_round(b, attacker, round) else { return };
    let mname = b.units[m].side_name.clone().unwrap_or_default();
    if !has_room(b, m) {
        b.log(format!("      {}: {}'s network has no room left: the sensor has no effect (p.111).", aname, mname));
        return;
    }
    let turn = turn_of(b, attacker);
    let team = b.units[attacker].team.clone();
    b.chaff.sensors.push(Sensor { owner: attacker, team, hex: hex.to_string(), master: m, placed: turn });
    b.log(format!("      {}: a remote C3 sensor lies in {}: it works from turn {} through turn {} as a Slave of {} (p.111).", aname, hex, turn + 1, turn + WORKS_TURNS, mname));
    b.ev("C3RS").unit(attacker).emit(b);
}

/// The working sensors of the networks in `net` (the linked members), on turn `turn`.
pub fn working_for(b: &Battle, net: &[UnitId], turn: i64) -> Vec<Sensor> {
    b.chaff.sensors.iter().filter(|s| s.works(turn) && net.contains(&s.master)).cloned().collect()
}

/// The most damage one shot of weapon `w` can deliver (a missile rack counts every missile).
fn shot_damage(b: &Battle, u: UnitId, w: ItemId) -> i64 {
    let it = &b.units[u].items[w];
    let per = it.damage_per_shot.unwrap_or(0);
    if it.damage_type.as_deref() == Some("Missile") { per * it.rack_size.unwrap_or(1).max(1) } else { per }
}

/// A weapon hit the hex by `margin`: an enemy sensor there dies when the weapon can do more than 2 points and the margin is 2 or more (p.111).
pub fn struck(b: &mut Battle, attacker: UnitId, w: ItemId, hex: &str, margin: i64) {
    if is_launcher(b, attacker, w) || shot_damage(b, attacker, w) <= KILL_DAMAGE || margin < KILL_MARGIN {
        return;
    }
    let turn = turn_of(b, attacker);
    let team = b.units[attacker].team.clone();
    let before = b.chaff.sensors.len();
    b.chaff.sensors.retain(|s| !(s.hex == hex && s.team != team && s.deployed(turn)));
    if b.chaff.sensors.len() < before {
        let aname = b.units[attacker].side_name.clone().unwrap_or_default();
        b.log(format!("      {}'s hit destroys the remote C3 sensor in {} (p.111).", aname, hex));
    }
}
