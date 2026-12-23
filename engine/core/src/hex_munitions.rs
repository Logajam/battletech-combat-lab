// Munitions that land on a hex instead of dealing damage (Core pp.190-193): Smoke IV and Inferno IV Arrow rounds, Thunder IV
// rounds and thunder missiles. They need three things the engine did not have: hexes on fire (Core p.123), smoke that thins
// (smoke.rs) and minefields (Core p.156). Rust only; no bot lays any of these (a bot never picks a plan that deals no damage).
//
//   SMOKE IV (p.190): the struck hex and the six next to it fill with heavy smoke, 2 levels high; it thins to light in the End
//     Phase of the next turn and is gone the turn after. Smoke made in a hex that has smoke upgrades light to heavy.
//   INFERNO IV (p.190): the struck hex and the six next to it burn, and every unit in them gains 10 heat in that turn's Heat
//     Phase (a heat-dissipating armor 'Mech takes none). A fire burns for the rest of the game (p.123). Hexes that burn count
//     as light smoke (p.124). A 'Mech gains 2 heat for each burning hex it WALKS through (a jump over one costs none) and 5 for
//     standing in one at the start of the Heat Phase; heat-dissipating armor is immune (p.124). Fire is not tied to what the
//     hex is made of: Inferno IV rounds say "fill the hex", so any hex burns (the rules for setting woods alight with inferno
//     SRMs, p.123, are NOT built).
//   THUNDER (pp.191, 193): a minefield in the struck hex: Thunder IV rounds lay a Heavy one (6 damage groupings), thunder
//     missiles of class 10-15 a Light one (2) and of class 20 a Medium one (4); under class 10 none. A Light field added to an
//     existing field of the same side adds 2 groupings, a Medium 4, to at most 6. Density: 1-2 groupings Light (TN 9), 3-4
//     Medium (TN 8), 5-6 Heavy (TN 7) (p.156).
//   MINEFIELD TRIGGER (p.156): a unit that enters the hex on the ground, or ends a jump in it, makes the field roll 2D6 against
//     its Target Number, every field there on its own (friend or foe). A hit rolls the Kick Location Table front column for
//     each damage grouping, 5 points each, and the field loses one grouping; a miss changes nothing. Minefields stay
//     visible: no hidden-information rules.
//   Clearing minefields by artillery or a 15-damage missile (p.156): `clear_by_blast`. NOT BUILT: popup emplacements; infantry / hover / VTOL
//     (which never trigger them; the engine has only 'Mechs).
use crate::battle::{Battle, UnitId};
use crate::hex_geometry;
use crate::mech_state::DamageType;

/// Damage a minefield grouping deals (p.156 Strikes table footnote: "All Damage Value groupings are five points").
pub const MINE_GROUP_DAMAGE: i64 = 5;
pub const MINE_MAX_CLUSTERS: i64 = 6;
/// Inferno IV heat to a unit in the burning hexes (Core p.190).
pub const INFERNO_IV_HEAT: i64 = 10;
/// Heat for each burning hex walked through, and for standing in one at the start of the Heat Phase (p.124).
pub const FIRE_MOVE_HEAT: i64 = 2;
pub const FIRE_HEAT_PHASE_HEAT: i64 = 5;

#[derive(Clone, Debug, PartialEq)]
pub struct Minefield {
    pub hex: String,
    /// the team that laid it
    pub owner: String,
    /// damage groupings left (1-6)
    pub clusters: i64,
}

impl Minefield {
    /// Target Number by density (p.156).
    pub fn tn(&self) -> i64 {
        if self.clusters >= 5 { 7 } else if self.clusters >= 3 { 8 } else { 9 }
    }
    pub fn density(&self) -> &'static str {
        if self.clusters >= 5 { "Heavy" } else if self.clusters >= 3 { "Medium" } else { "Light" }
    }
}

fn xy_label(xy: (i64, i64)) -> Option<String> {
    hex_geometry::hex_label(xy.0, xy.1).ok()
}

/// The hex and the six hexes around it that are on the board.
pub fn hex_and_ring(b: &Battle, centre: (i64, i64)) -> Vec<String> {
    let centre = hex_geometry::ground(centre);
    let mut out = Vec::new();
    for (dx, dy) in std::iter::once((0, 0)).chain(hex_geometry::FACING_DELTAS.iter().copied()) {
        if let Some(l) = xy_label((centre.0 + dx, centre.1 + dy)) {
            if b.board.hexes.contains_key(&l) {
                out.push(l);
            }
        }
    }
    out
}

fn unit_xy(b: &Battle, u: UnitId) -> Option<(i64, i64)> {
    b.units[u].hex.as_deref().and_then(|h| hex_geometry::parse_hex_label(h).ok())
}

/// Smoke IV rounds land on `impact`: heavy smoke in it and the ring (p.190).
pub fn smoke_iv(b: &mut Battle, impact: (i64, i64), turn: i64) {
    let labels = hex_and_ring(b, impact);
    let changed = !labels.is_empty();
    for label in labels {
        let old = b.board.hexes[&label].smoke.clone();
        let until = old.as_ref().map_or(turn + 2, |o| o.until.max(turn + 2));
        b.board.hexes.get_mut(&label).unwrap().smoke = Some(crate::board_parser::Smoke { density: crate::smoke::HEAVY.to_string(), until, thin_at: turn + 1 });
        b.smoky.insert(label.clone());
        b.log(format!("      Smoke IV: heavy smoke fills {} (thins to light in the End Phase of turn {}, gone in turn {}; p.190).", label, turn + 1, turn + 2));
    }
    // the board's caches are cleared once, after the whole ring (code review E12)
    if changed {
        b.board_changed();
    }
}

/// Inferno IV rounds land on `impact`: fire in the hex and its ring, and 10 heat to every unit in them (p.190).
pub fn inferno_iv(b: &mut Battle, impact: (i64, i64)) {
    let labels = hex_and_ring(b, impact);
    let mut changed = false;
    for label in &labels {
        if b.fires.insert(label.clone()) {
            b.log(format!("      Inferno IV: {} is on fire (it burns for the rest of the game; p.123).", label));
        }
        // a hex on fire counts as light smoke (p.124)
        if b.board.hexes[label].smoke.is_none() {
            b.board.hexes.get_mut(label).unwrap().smoke = Some(crate::board_parser::Smoke { density: crate::smoke::LIGHT.to_string(), until: i64::MAX / 2, thin_at: 0 });
            changed = true;
            b.smoky.insert(label.clone());
        }
    }
    // once, after the whole ring (code review E12)
    if changed {
        b.board_changed();
    }
    for u in 0..b.units.len() {
        if b.is_destroyed(u) || crate::carriers::aboard(b, u) {
            continue;
        }
        let in_it = unit_xy(b, u).map(hex_geometry::ground).and_then(xy_label).is_some_and(|l| labels.contains(&l));
        if in_it {
            let hda = crate::attack_resolution::has_heat_dissipating_armor(&b.units[u]);
            crate::advanced_weapons::outside_heat(b, u, INFERNO_IV_HEAT, "Inferno IV rounds", hda);
        }
    }
}

/// Add a minefield of `clusters` groupings for `owner` in `label`, joining the owner's field already there (p.193).
pub fn lay_minefield(b: &mut Battle, label: &str, owner: &str, clusters: i64) {
    if let Some(m) = b.minefields.iter_mut().find(|m| m.hex == label && m.owner == owner) {
        m.clusters = (m.clusters + clusters).min(MINE_MAX_CLUSTERS);
        let (c, d) = (m.clusters, m.density());
        b.log(format!("      The minefield at {} grows to {} damage groupings ({} density; pp.156, 193).", label, c, d));
    } else {
        let m = Minefield { hex: label.to_string(), owner: owner.to_string(), clusters: clusters.min(MINE_MAX_CLUSTERS) };
        let d = m.density();
        b.log(format!("      A {} minefield ({} damage groupings) is laid in {} (pp.156, 193).", d, m.clusters, label));
        b.minefields.push(m);
    }
}

/// Damage groupings a thunder missile launcher of this class lays: 10-15 Light (2), 20 Medium (4), under 10 none (p.193).
pub fn thunder_missile_clusters(class: i64) -> i64 {
    if class >= 20 { 4 } else if class >= 10 { 2 } else { 0 }
}

/// A unit has entered `label` on the ground (or ended a jump there): every minefield in it attacks (p.156).
pub fn trigger(b: &mut Battle, u: UnitId, label: &str) {
    let ids: Vec<usize> = b.minefields.iter().enumerate().filter(|(_, m)| m.hex == label).map(|(i, _)| i).collect();
    if ids.is_empty() {
        return;
    }
    let name = b.units[u].side_name.clone().unwrap_or_default();
    if b.units[u].infantry().is_some() || b.units[u].vehicle().is_some_and(|v| !v.motive.sets_off_mines()) {
        b.log(format!("    {} passes over the minefield at {} without setting it off (Core p.156).", name, label));
        return;
    }
    let mut spent: Vec<usize> = Vec::new();
    for i in ids {
        if b.is_destroyed(u) {
            break;
        }
        let (tn, groups, owner, density) = {
            let m = &b.minefields[i];
            (m.tn(), m.clusters, m.owner.clone(), m.density())
        };
        let roll = b.roll_2d6();
        if roll < tn {
            b.log(format!("    {} enters {}: {}'s {} minefield attacks, needs {}, rolled {} - misses (p.156).", name, label, owner, density, tn, roll));
            continue;
        }
        b.log(format!("    {} enters {}: {}'s {} minefield attacks, needs {}, rolled {} - HIT: {} damage groupings of {} (p.156).", name, label, owner, density, tn, roll, groups, MINE_GROUP_DAMAGE));
        b.mine_hit = true;
        b.ev("BLAST").unit(u).sub("mine").what(label).n(0).emit(b); // the explosion graphic: small bursts at ground level
        for _ in 0..groups {
            if b.is_destroyed(u) {
                break;
            }
            if b.units[u].vehicle().is_some() {
                crate::vehicle_crits::strike(b, u, MINE_GROUP_DAMAGE, DamageType::AreaEffect, "front", "", Default::default());
                continue;
            }
            if b.units[u].proto().is_some() {
                crate::proto::strike(b, u, MINE_GROUP_DAMAGE, DamageType::AreaEffect, "", true);
                continue;
            }
            let loc = crate::physical::location(b, "kick", "front", u);
            b.log(format!("      Kick Location Table (front): {}.", loc));
            crate::damage_resolution::apply_damage(b, u, &loc, crate::pyfmt::Num::I(MINE_GROUP_DAMAGE), "armor", DamageType::AreaEffect);
        }
        b.minefields[i].clusters -= 1;
        if b.minefields[i].clusters <= 0 {
            spent.push(i);
        }
    }
    spent.sort_unstable_by(|a, b| b.cmp(a));
    for i in spent {
        let m = b.minefields.remove(i);
        b.log(format!("      {}'s minefield at {} is used up.", m.owner, m.hex));
    }
}

/// Heat from fire for the Heat Phase: 5 for a 'Mech standing in a burning hex (p.124). Heat-dissipating armor is immune.
pub fn fire_heat_phase(b: &Battle, u: UnitId) -> i64 {
    if b.fires.is_empty() || crate::attack_resolution::has_heat_dissipating_armor(&b.units[u]) {
        return 0;
    }
    let burning = b.units[u].hex.as_ref().is_some_and(|h| b.fires.contains(hex_geometry::ground_label(h)));
    if burning { FIRE_HEAT_PHASE_HEAT } else { 0 }
}

/// A 'Mech has walked into `label`: 2 heat if it burns (p.124), added to its outside heat for the Heat Phase (the Movement Phase's
/// own heat is worked out afresh at the end of the move). Heat-dissipating armor is immune.
pub fn fire_move_heat(b: &mut Battle, u: UnitId, label: &str) {
    let label = hex_geometry::ground_label(label);
    if !b.fires.contains(label) || crate::attack_resolution::has_heat_dissipating_armor(&b.units[u]) {
        return;
    }
    crate::advanced_weapons::outside_heat(b, u, FIRE_MOVE_HEAT, &format!("burning {}", label), false);
}

/// A hex munition lands on `impact` (a hit or a scatter's end). Returns false for a munition that is not a hex effect.
pub fn land(b: &mut Battle, attacker: UnitId, weapon: usize, munition: &str, impact: (i64, i64)) -> bool {
    let turn = b.units[attacker].turn_number;
    let wname = b.units[attacker].items[weapon].name.clone();
    let impact = hex_geometry::ground(impact);
    let label = xy_label(impact).unwrap_or_default();
    match munition {
        "smoke" => {
            b.log(format!("    {} strikes {}: smoke (p.190).", wname, label));
            smoke_iv(b, impact, turn);
        }
        "inferno_iv" => {
            b.log(format!("    {} strikes {}: inferno (p.190).", wname, label));
            inferno_iv(b, impact);
        }
        "thunder" => {
            let arrow = crate::weapon_profiles::is_arrow(b, attacker, weapon);
            let class = b.units[attacker].items[weapon].rack_size.unwrap_or(0);
            let clusters = if arrow { MINE_MAX_CLUSTERS } else { thunder_missile_clusters(class) };
            if clusters == 0 {
                b.log(format!("    {} strikes {}: a launcher under class 10 lays no minefield (p.193).", wname, label));
                return true;
            }
            b.log(format!("    {} strikes {}: thunder (pp.191, 193).", wname, label));
            let owner = b.units[attacker].team.clone().unwrap_or_default();
            lay_minefield(b, &label, &owner, clusters);
        }
        "mine_clearance" => {
            // the volley's rated damage: missiles x damage a missile (LRM 1, SRM 2)
            let rack = b.units[attacker].items[weapon].rack_size.unwrap_or(0);
            let per = if wname.to_uppercase().contains("SRM") { 2 } else { 1 };
            crate::tac_munitions::clear_mines(b, &label, rack * per);
        }
        _ => return false,
    }
    true
}


/// CLEARING MINEFIELDS by a blast (Core p.156; Daniel, 2026-12-12): a hex struck by artillery (or a missile volley of 15+ damage declared at the
/// hex to clear it) - each minefield controller in the hex rolls 2D6 separately, and any 5+ removes every minefield there, friend's and foe's
/// alike. Only the struck hex counts, whatever the radius; the minefields removed this way do not explode.
/// AIRBURST MORTARS (TO:AUE p.185): the whole volley goes off over the hex, no Cluster Hits roll: one point a shell to EVERY unit in the hex
/// (friend or foe), delivered in 1-point clusters; only a unit inside a building escapes (the building takes the damage: not built, buildings
/// do not take area damage here yet). `shells` is the mortar's rack. The minefields in the hex are untouched (the shells are not mine-clearing).
pub fn airburst(b: &mut Battle, attacker: UnitId, weapon: usize, impact: (i64, i64)) {
    let shells = b.units[attacker].items[weapon].rack_size.unwrap_or(1).max(1);
    let from = b.units[attacker].hex.as_deref().and_then(|h| hex_geometry::parse_hex_label(h).ok());
    let label = hex_geometry::hex_label(impact.0, impact.1).unwrap_or_default();
    let mut any = false;
    b.ev("BLAST").unit(attacker).sub("ripple").what(&label).n(0).emit(b); // the explosion graphic: a ripple of small bursts
    for u in 0..b.units.len() {
        if b.is_destroyed(u) || b.units[u].aloft() || crate::carriers::aboard(b, u) {
            continue;
        }
        let Some(xy) = b.units[u].hex.as_deref().and_then(|h| hex_geometry::parse_hex_label(h).ok()) else { continue };
        if xy != impact {
            continue;
        }
        any = true;
        let name = b.units[u].side_name.clone().unwrap_or_default();
        let facing = hex_geometry::compass_to_facing(&b.units[u].facing).unwrap();
        let side = crate::attack_resolution::attack_side_on(b, u, from.unwrap_or(impact), xy, facing, crate::attack_resolution::standing(), crate::attack_resolution::standing());
        b.log(format!("      {} is under the airburst over {}: {} shells, 1 damage each in 1-point clusters (TO:AUE p.185).", name, label, shells));
        crate::attack_resolution::resolve_airburst(b, u, shells, &side, crate::attack_resolution::Cover::No);
    }
    if !any {
        b.log(format!("      The airburst over {} finds nothing there.", label));
    }
}

pub fn clear_by_blast(b: &mut Battle, label: &str) {
    let mut owners: Vec<String> = Vec::new();
    for m in b.minefields.iter().filter(|m| m.hex == label) {
        if !owners.contains(&m.owner) {
            owners.push(m.owner.clone());
        }
    }
    if owners.is_empty() {
        return;
    }
    let mut cleared = false;
    for o in &owners {
        let roll = b.roll_2d6();
        b.log(format!("      Minefield in {} ({}): clearing roll {} ({}; p.156).", label, o, roll, if roll >= 5 { "5+: cleared" } else { "stays" }));
        cleared |= roll >= 5;
    }
    if cleared {
        b.minefields.retain(|m| m.hex != label);
        b.log(format!("      Every minefield in {} is cleared (p.156).", label));
    }
}
