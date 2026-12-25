// Chaff pods (TO:AUE p.111; the owner, 2026-12-10: "All of those need to be built"). A one-shot pod, declared at the end of the Movement Phase:
// it fills the unit's hex with a cloud that lasts that turn's Ranged Attack and Physical Attack Phases, then disperses. The cloud
//   - blocks sight like light smoke (smoke.rs);
//   - is a one-hex ECM field no ECCM can take down: a unit in it counts as standing in ECM hostile to everyone (electronics.rs);
//   - works as an anti-missile system against every missile attack on a unit in the hex, standard MRMs and rocket launchers excepted
//     (resolved with the real AMS rules in attack_resolution.rs: it engages every such hit, as an extra system).
// It affects friend and foe alike. Not built: the pod exploding for 3 damage when it is hit unfired; a person's choice in the Lab (bots
// fire it by the rule `bot_launch` below; a person's choice is a backlog item).
use crate::battle::{Battle, UnitId};
use crate::damage_resolution::get_weapons;
use crate::equipment::ItemId;

#[derive(Clone, Debug, Default)]
pub struct ChaffState {
    /// clouds: (hex label, the turn it lasts through)
    pub clouds: Vec<(String, i64)>,
    /// pods already fired: (unit, item)
    pub spent: Vec<(UnitId, ItemId)>,
    /// C3 Emergency Masters' state (c3em.rs); kept here with the other once-a-battle gear
    pub em: Vec<crate::c3em::EmergencyMaster>,
    /// where each unit started its move this turn (for the mine dispenser's two hexes)
    pub starts: std::collections::BTreeMap<UnitId, String>,
    /// units whose person has armed the booby trap this phase (booby.rs `fire_armed`)
    pub armed: Vec<UnitId>,
    /// units under a magnetic pulse: the turn it lasts through (tac_munitions.rs)
    pub emp: std::collections::BTreeMap<UnitId, i64>,
    /// arms struck by a Bola pod: (unit, location, the turn it lasts through)
    pub bola_arms: Vec<(UnitId, String, i64)>,
    /// units owed a piloting roll for a Bola pod in a leg, at the end of the Weapon Attack Phase
    pub bola_psr: Vec<UnitId>,
    /// remote C3 sensors lying on the board (c3rs.rs)
    pub sensors: Vec<crate::c3rs::Sensor>,
    /// iNarc Nemesis pods lying in hexes (electronics.rs `HexPod`)
    pub hex_pods: Vec<crate::electronics::HexPod>,
}

fn is_pod(b: &Battle, u: UnitId, id: ItemId) -> bool {
    let it = &b.units[u].items[id];
    it.category.as_deref() != Some("ammo") && crate::equipment_systems::norm(it.canonical.as_deref().unwrap_or(&it.name)).contains("CHAFFPOD")
}

/// The unit's chaff pods that are working and unfired.
pub fn ready_pods(b: &Battle, u: UnitId) -> Vec<ItemId> {
    let dead = crate::electronics::dead(&b.units[u]);
    let mut out = Vec::new();
    for slots in b.units[u].crits.values() {
        for s in slots {
            let crate::equipment::Slot::Item(id) = s else { continue };
            if !dead.contains(id) && is_pod(b, u, *id) && !b.chaff.spent.contains(&(u, *id)) && !out.contains(id) {
                out.push(*id);
            }
        }
    }
    out
}

/// Does a cloud fill hex `label` this turn?
pub fn in_cloud(b: &Battle, label: &str, turn: i64) -> bool {
    b.chaff.clouds.iter().any(|(h, t)| h == label && *t == turn)
}

/// Is unit `u` standing in a cloud now?
pub fn unit_in_cloud(b: &Battle, u: UnitId) -> bool {
    b.units[u].hex.as_deref().is_some_and(|h| in_cloud(b, h, b.units[u].turn_number))
}

/// Does the cloud over the target engage this missile attack? (Not standard MRMs and rocket launchers: TO:AUE p.111.)
pub fn engages(b: &mut Battle, attacker: UnitId, w: ItemId, target: UnitId) -> bool {
    if !unit_in_cloud(b, target) {
        return false;
    }
    let n = crate::weapon_rules::canonical_name(b, attacker, w);
    if n.contains("ROCKETLAUNCHER") || n.contains("MRM") {
        return false;
    }
    crate::ams::engageable(b, attacker, w) || crate::electronics::is_narc(b, attacker, w)
}

/// Fire pod `id` of unit `u` in its hex.
pub fn fire(b: &mut Battle, u: UnitId, id: ItemId) {
    let turn = b.units[u].turn_number;
    let Some(label) = b.units[u].hex.clone() else { return };
    b.chaff.spent.push((u, id));
    b.chaff.clouds.push((label.clone(), turn));
    crate::smoke::add(b, &label, crate::smoke::LIGHT, turn, "a chaff pod");
    let name = b.units[u].side_name.clone().unwrap_or_default();
    b.log(format!("  [CHAFF] {} fires a chaff pod in {}: a cloud (light smoke, one-hex ECM, anti-missile screen) lasts through this turn's attacks (TO:AUE p.111).", name, label));
    b.ev("CHAFF").unit(u).emit(b);
}

/// What the Devices step of the TAG phase offers one unit (the owner, 2026-12-10: chaff pods and mine dispensers are used in the TAG phase, the pods
/// before any TAG roll): its unfired pods, its mine dispensers with a shot left, and the two hexes a mine may go in (where it started its move,
/// where it ended it).
#[derive(Clone, Debug, Default)]
pub struct DeviceOffer {
    pub chaff: Vec<ItemId>,
    pub mines: Vec<ItemId>,
    pub mine_hexes: Vec<String>,
    /// hexes whose command-detonated mines this unit's side may set off now (TO:AR p.177)
    pub detonate: Vec<String>,
}

/// A person's answer: the pod to fire, and/or the dispenser and hex to lay a minefield in.
#[derive(Clone, Debug, Default)]
pub struct DeviceAnswer {
    pub chaff: Option<ItemId>,
    /// dispensers and the hex each lays in (a dispenser is used once a turn; a unit with four can lay in two hexes, two each)
    pub mines: Vec<(ItemId, String)>,
    pub detonate: Vec<String>,
}

/// Which kind of device an item is (the weapons grid shows them like weapons): "chaff", "mine" or "booby".
pub fn device_kind(name: &str) -> Option<&'static str> {
    let n = crate::equipment_systems::norm(name);
    if n.contains("CHAFFPOD") {
        Some("chaff")
    } else if n.contains("MINEDISPENSER") {
        Some("mine")
    } else if n.contains("BOOBYTRAP") {
        Some("booby")
    } else {
        None
    }
}

/// Has this device nothing left to give (a pod fired, a dispenser with both its shots laid)?
pub fn spent(b: &Battle, u: UnitId, id: ItemId) -> bool {
    match device_kind(&b.units[u].items[id].name) {
        Some("chaff") => b.chaff.spent.contains(&(u, id)),
        Some("mine") => b.chaff.spent.iter().filter(|x| **x == (u, id)).count() >= crate::mine_dispenser::SHOTS_PER_DISPENSER,
        _ => false,
    }
}

/// What this unit could use now, or None.
pub fn offer(b: &mut Battle, u: UnitId) -> Option<DeviceOffer> {
    if b.is_destroyed(u) || b.units[u].hex.is_none() || b.units[u].shutdown || crate::mech_state::all_crew_unconscious(&b.units[u]) {
        return None;
    }
    let chaff = ready_pods(b, u);
    let mines = crate::mine_dispenser::ready(b, u);
    let team = b.units[u].team.clone().unwrap_or_default();
    let turn = b.units[u].turn_number;
    let detonate = if b.units[u].side_name.as_deref().is_some_and(|n| b.player.is_player(n)) { crate::hex_munitions::may_detonate(b, &team, turn, None) } else { Vec::new() };
    if chaff.is_empty() && mines.is_empty() && detonate.is_empty() {
        return None;
    }
    let mut mine_hexes: Vec<String> = Vec::new();
    if !mines.is_empty() {
        for h in [b.chaff.starts.get(&u).cloned(), b.units[u].hex.clone()].into_iter().flatten() {
            if !mine_hexes.contains(&h) {
                mine_hexes.push(h);
            }
        }
    }
    Some(DeviceOffer { chaff, mines, mine_hexes, detonate })
}

/// A bot's use of its devices (a person's unit goes through `DeviceAnswer`): a pod when an enemy with missiles is within 21 hexes (a long LRM's
/// reach); a mine in its end hex when an enemy is within 12. Bot setup, not a rule choice.
pub fn bot_use(b: &mut Battle, u: UnitId) {
    let Some(o) = offer(b, u) else { return };
    if let Some(&id) = o.chaff.first() {
        let mut threatened = false;
        for e in crate::forces::enemies_of(b, u) {
            if b.is_destroyed(e) || b.units[e].hex.is_none() {
                continue;
            }
            if crate::forces::distance(b, u, e).is_some_and(|d| d <= 21) && get_weapons(&b.units[e]).into_iter().any(|w| crate::ams::engageable(b, e, w)) {
                threatened = true;
                break;
            }
        }
        if threatened {
            fire(b, u, id);
        }
    }
    // a bot lays one shot from its first dispenser (it thinks in single shots, not hexes)
    if let Some(&id) = o.mines.first() {
        if crate::forces::enemies_of(b, u).into_iter().any(|e| !b.is_destroyed(e) && b.units[e].hex.is_some() && crate::forces::distance(b, u, e).is_some_and(|d| d <= 12)) {
            if let Some(h) = b.units[u].hex.clone() {
                crate::mine_dispenser::lay(b, u, id, &h);
            }
        }
    }
}

/// Apply a person's answer (already checked against the offer).
pub fn apply(b: &mut Battle, u: UnitId, ans: &DeviceAnswer) {
    if let Some(id) = ans.chaff {
        fire(b, u, id);
    }
    let team = b.units[u].team.clone().unwrap_or_default();
    for hex in &ans.detonate {
        crate::hex_munitions::detonate(b, &team, hex, None);
    }
    // battle armor: one trooper lays a turn (TO:AUE p.137)
    let most = if b.units[u].infantry().is_some() { 1 } else { ans.mines.len() };
    for (id, hex) in ans.mines.iter().take(most) {
        crate::mine_dispenser::lay(b, u, *id, hex);
    }
}
