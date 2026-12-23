//! HYDRA'S GEAR DECISIONS (2026-12-22; INTEGRATION__HYDRA.md, "Gear"): the questions a 'Mech's equipment asks each turn that are not a move, a
//! target or a weapon - charge a capacitor, raise a shield. Each is answered with the numbers the rest of Hydra uses: damage, priced by what it
//! does to the end of the battle, and heat.
use crate::battle::{Battle, UnitId};
use crate::equipment::ItemId;

fn on(b: &Battle, key: &str) -> bool {
    !(b.cfg.has(key) && !b.cfg.b(key))
}

/// A gun of this medium range or more fires on the way in, beside a PPC (medium 12, a light PPC's too).
const LONG_GUN: i64 = 10;

/// CHARGE THIS PPC'S CAPACITOR (Core p.188)? Asked after the unit has declared its fire, for an empty capacitor whose PPC stays silent. A charge
/// costs 5 heat now, 5 more each turn it is held and 5 with the shot, for 5 damage, and a charged PPC blows up when it is hit; so it pays only with
/// heat the sinks would have thrown away. Two tests:
///   * NOW: the heat still free would have paid for the PPC itself and the charge (it is silent for want of a shot, not of cooling);
///   * THEN: the sinks can pay for every gun that reaches as far as this PPC does, all at once, with this charge in it. Where they cannot, the
///     charge only takes the place of another gun: an Awesome with eight light PPCs and four capacitors that charged on the first test alone lost
///     its mirror duels 86 to 111. (Short-range guns do not count: the charge is spent on the way in.)
/// (Never in place of a shot: 15 damage every other turn is less than 10 every turn.)
pub fn charges(b: &mut Battle, u: UnitId, ppc: ItemId, firing: &[ItemId]) -> bool {
    if !on(b, "HYDRA_CAPACITOR") {
        return false;
    }
    let charge = crate::capacitor::CHARGE_HEAT;
    let heat = |b: &Battle, ws: &[ItemId]| -> i64 { ws.iter().map(|w| b.units[u].items[*w].heat.unwrap_or(0)).sum() };
    let moved = b.units[u].movement_heat;
    let free = crate::heat::weapon_heat_budget(b, u, moved) - heat(b, firing);
    if free < heat(b, &[ppc]) + charge {
        return false;
    }
    let gone = crate::ammo::unavailable_weapons(&b.units[u]);
    let guns: Vec<ItemId> = crate::damage_resolution::get_weapons(&b.units[u]).into_iter().filter(|w| !gone.contains(w)).collect();
    let reach = |b: &Battle, w: ItemId| b.units[u].items[w].weapon_range.as_ref().map_or(0, |r| r.medium);
    let far = reach(b, ppc);
    let guns: Vec<ItemId> = guns.into_iter().filter(|w| reach(b, *w) >= far.min(LONG_GUN)).collect();
    // charges already chosen this phase will be in their PPCs too
    let chosen = b.units[u].capacitors.iter().filter(|c| b.units[u].items[**c].charging == Some(true)).count() as i64;
    let cold = b.units[u].current_heat.max(0);
    let run = 2;
    crate::heat::weapon_heat_budget(b, u, run) + cold >= heat(b, &guns) + charge * (chosen + 1)
}

/// The share of a hit from this side that lands where a RAISED shield protects and a lowered one does not (the torso, center torso and leg of its
/// side, Core p.195) on the 'Mech Hit Location Table: 16 rolls of 36 from the front, about as many from a side, none from behind.
const RAISED_SHARE: f64 = 16.0 / 36.0;

/// The size of the hits a unit's guns make, weighted by the damage: a shield takes its absorbance off every one.
fn blocked_share(b: &Battle, e: UnitId, absorbs: i64) -> f64 {
    let (mut all, mut kept) = (0.0, 0.0);
    for w in crate::damage_resolution::get_weapons(&b.units[e]) {
        let it = &b.units[e].items[w];
        let per = it.damage_per_shot.unwrap_or(5).max(1);
        let rack = it.rack_size.unwrap_or(1).max(1);
        // missiles land in groups of five points (LRM) or two (SRM); a gun's hit is its whole damage
        let size = if it.damage_type.as_deref() == Some("Missile") { if per >= 2 { per } else { 5 } } else { per };
        let total = (per * rack) as f64;
        all += total;
        kept += total * (absorbs.min(size) as f64 / size as f64);
    }
    if all > 0.0 { kept / all } else { 0.0 }
}

/// The best priced shot of `u` as it stands (over the enemies it could fire at).
fn best_shot(b: &mut Battle, u: UnitId, price: &dyn Fn(UnitId) -> f64) -> f64 {
    let mut best = 0.0f64;
    for e in crate::bot_targets::candidates(b, u) {
        if let Some((_, dmg, _)) = crate::bot_targets::dry_declare_as(b, u, e, false) {
            best = best.max(price(e) * dmg);
        }
    }
    best
}

/// What each enemy's best fire would cost `u` as everyone stands, priced, by the share of that fire it would draw (its other targets are `u`'s
/// friends: the attention share of the Mover), and the side it arrives on.
fn incoming(b: &mut Battle, u: UnitId, mine: &[crate::hydra::Entry], theirs: &[crate::hydra::Entry], price: &dyn Fn(UnitId) -> f64) -> Vec<(UnitId, f64, String)> {
    let mut out = Vec::new();
    for e in theirs {
        if b.units[e.unit].hex.is_none() {
            continue;
        }
        let (mut here, mut on, mut most) = (0.0, String::new(), 0.0f64);
        for f in mine {
            if b.units[f.unit].hex.is_none() {
                continue;
            }
            if let Some((_, dmg, side)) = crate::bot_targets::dry_declare_as(b, e.unit, f.unit, false) {
                if f.unit == u {
                    (here, on) = (price(u) * dmg, side);
                } else {
                    most = most.max(price(f.unit) * dmg);
                }
            }
        }
        if here > 0.0 {
            out.push((e.unit, here * here / (here + most), on));
        }
    }
    out
}

/// STEALTH ARMOR AND THE SIGNATURE SYSTEMS on or off (Core pp.202, 209; asked in the End Phase, for the next turn). They make a unit harder to hit
/// at medium and long range and cost 6 or 10 heat a turn. Hydra looks at both turns it could have, everyone where they stand now: with the systems
/// on, fewer hits taken; with them off, more guns fired. The better one stands; with nothing between them they stay on (nobody is in reach yet).
pub fn review_stealth(b: &mut Battle, u: UnitId) {
    if !on(b, "HYDRA_STEALTH") || b.units[u].hex.is_none() {
        return;
    }
    const KINDS: [&str; 4] = ["stealth_armor", "null_signature", "void_signature", "chameleon"];
    let was = b.units[u].systems_off.clone();
    let rest: Vec<String> = was.iter().filter(|k| !KINDS.contains(&k.as_str())).cloned().collect();
    b.units[u].systems_off = rest.clone();
    if crate::equipment_systems::active_stealth(&b.units[u]).is_empty() {
        b.units[u].systems_off = was;
        return;
    }
    let mut dark = rest.clone();
    dark.extend(KINDS.iter().map(|k| k.to_string()));
    let stays = {
        let (mine, theirs) = crate::hydra::ledger(b, u);
        let prices = crate::hydra::prices_with(&mine, &theirs, &crate::hydra::Shape::of(b));
        let price = move |x: UnitId| prices.get(&x).copied().unwrap_or(1.0);
        let worth = |b: &mut Battle| best_shot(b, u, &price) - incoming(b, u, &mine, &theirs, &price).iter().map(|x| x.1).sum::<f64>();
        let with = worth(b);
        b.units[u].systems_off = dark.clone();
        with >= worth(b)
    };
    let after = if stays { rest } else { dark };
    if after.len() != was.len() {
        b.log(format!("    {}: stealth {}.", b.units[u].side_name.clone().unwrap_or_default(), if stays { "on" } else { "off, for its heat" }));
    }
    b.units[u].systems_off = after;
}

/// RAISE A SHIELD this phase (Core p.195)? A raised shield takes its absorbance off every hit on the torsos and the leg beside it, and silences
/// the weapons (and limbs) mounted there. In the fire phase Hydra weighs the two, both priced: the damage the shield would stop, from each enemy
/// by the share of its fire this unit would draw, against what its own best shot loses. In the Physical Attack Phase it keeps the shield down:
/// raised there too it did worse (184 to 210).
pub fn raises(b: &mut Battle, u: UnitId, arms: &[String], phase: &str) -> Option<String> {
    if !on(b, "HYDRA_SHIELD") || phase != "Ranged" {
        return None;
    }
    let (mine, theirs) = crate::hydra::ledger(b, u);
    let prices = crate::hydra::prices_with(&mine, &theirs, &crate::hydra::Shape::of(b));
    let price = move |x: UnitId| prices.get(&x).copied().unwrap_or(1.0);
    let shields = crate::mech_state::mech_shields(&b.units[u]);
    let was = b.units[u].shield_raised.clone();
    let now = best_shot(b, u, &price);
    let mut best: Option<(f64, String)> = None;
    for arm in arms {
        let Some((_, _, size)) = shields.iter().find(|(a, _, _)| a == arm) else { continue };
        let absorbs = crate::mech_state::shield_row(size).1;
        let mut stops = 0.0;
        for (e, hurt, side) in incoming(b, u, &mine, &theirs, &price) {
            if side != "rear" {
                stops += hurt * RAISED_SHARE * blocked_share(b, e, absorbs);
            }
        }
        b.units[u].shield_raised = Some(serde_json::Value::String(arm.clone()));
        let lost = now - best_shot(b, u, &price);
        b.units[u].shield_raised = was.clone();
        let gain = stops - lost;
        if gain > 0.0 && best.as_ref().is_none_or(|(g, _)| gain > *g) {
            best = Some((gain, arm.clone()));
        }
    }
    best.map(|(_, a)| a)
}

/// MINEFIELDS (Core p.156): the mined hexes a Hydra unit will not walk into or land in. They lie in the open, laid by thunder rounds and dispensers,
/// so everyone knows where they are; going round one costs a movement point or two, walking in up to 20 points on the legs and a fall.
pub fn mined_hexes(b: &Battle, u: UnitId) -> Vec<(i64, i64)> {
    if b.minefields.is_empty() || b.units[u].bot != "hydra" || b.units[u].side_name.as_deref().is_some_and(|n| b.player.is_player(n)) {
        return Vec::new();
    }
    let here = b.units[u].hex.clone();
    b.minefields.iter().filter(|m| Some(&m.hex) != here.as_ref()).filter_map(|m| crate::hex_geometry::parse_hex_label(&m.hex).ok()).collect()
}

/// WHERE TO AIM at an immobile 'Mech (Core p.70). Half of an aimed shot's hits land where it was aimed; the aim is free, but for the head, which costs
/// 3 more than an ordinary shot. The other bots take the center torso. Hydra weighs every place whose loss destroys the target: the damage
/// expected, plus the chance of destroying it this turn times all the life it has left.
///   A targeting computer may aim at a MOVING 'Mech for +3 (p.200). Weighed the same way it came out level, 171 to 168, so Hydra does not.
///   Returns None when there is nothing to choose.
#[allow(clippy::too_many_arguments)]
pub fn aims(b: &mut Battle, attacker: UnitId, target: UnitId, usable: &[ItemId], distance: i64, pre_tn: i64, side: &str, cover: i64, adjust: &crate::attack_resolution::Adjuster) -> Option<String> {
    use crate::attack_resolution::aimed_tn_adjust;
    use crate::fire_modes::TnAdjust;
    if !on(b, "HYDRA_AIM") || !crate::mech_state::is_immobile(&b.units[target]) || b.units[target].infantry().is_some() || b.units[target].proto().is_some() {
        return None;
    }
    let vital = vital_places(b, target, side);
    let life = crate::orchestrator::effective_hp(b, target);
    let moved = b.units[attacker].movement_heat;
    let budget = crate::heat::weapon_heat_budget(b, attacker, moved);
    let spread = b.units[target].vehicle().map(|v| crate::vehicle_tables::spread(v, side));
    let on_mech = |place: &str| crate::hit_location::table_for(side).iter().filter(|(_, l)| *l == place).map(|(r, _)| 6 - (r - 7).abs()).sum::<i64>() as f64 / 36.0;
    let rolls = |place: &str| match &spread {
        Some(s) => s.iter().filter(|(l, _)| *l == place).map(|(_, p)| p).sum(),
        None => on_mech(place),
    };
    let mut best: Option<(f64, String)> = None;
    for aim in vital.iter().map(|(l, _)| l.clone()) {
        let mut adj = adjust.clone();
        adj.aim = Some(aim.clone());
        adj.aim_mobile = false;
        adj.aim_adjust = aimed_tn_adjust(&aim, cover, true);
        // (chance to hit, damage a hit, hits, aimed) of each gun, the best for its heat first, as far as the heat allows
        let mut shots: Vec<(f64, f64, i64, bool)> = Vec::new();
        let mut guns: Vec<(f64, i64, (f64, f64, i64, bool))> = Vec::new();
        for &w in usable {
            if b.units[attacker].items[w].rear_mounted {
                continue;
            }
            let Some(range) = crate::weapon_selection::weapon_range_mod(b, attacker, w, distance) else { continue };
            let Ok(hit) = crate::expected_damage::expected_damage_per_hit(b, attacker, w, 0) else { continue };
            let bracket = crate::weapon_selection::range_bracket(b, attacker, w, distance);
            let p = crate::combat::hit_probability(pre_tn + range + adj.adjust(b, w, bracket, None));
            let cluster = crate::weapon_rules::is_cluster(b, attacker, w);
            let aimed = !cluster;
            let hits = if cluster { ((hit.f() / 5.0).round() as i64).max(1) } else { 1 };
            let heat = b.units[attacker].items[w].heat.unwrap_or(0);
            if p > 0.0 {
                guns.push((p * hit.f(), heat, (p, hit.f() / hits as f64, hits, aimed)));
            }
        }
        guns.sort_by(|x, y| crate::fcmp::fcmp(y.0 / (y.1 as f64 + 1.0), x.0 / (x.1 as f64 + 1.0)));
        let (mut left, mut dealt) = (budget, 0.0);
        for (value, heat, shot) in guns {
            if heat <= left {
                left -= heat;
                dealt += value;
                shots.push(shot);
            }
        }
        // the vital place most likely to give way this turn
        let mut kill = 0.0f64;
        for (place, need) in &vital {
            let mut odds = vec![0.0f64; *need as usize + 1];
            odds[0] = 1.0;
            for (p, damage, hits, aimed) in &shots {
                let here = if *aimed { 0.5 * rolls(place) + if aim == *place { 0.5 } else { 0.0 } } else { rolls(place) };
                for _ in 0..*hits {
                    let q = p * here;
                    let step = damage.round().max(1.0) as usize;
                    for i in (0..odds.len()).rev() {
                        let x = odds[i];
                        if x > 0.0 && i < *need as usize {
                            odds[i] = x * (1.0 - q);
                            odds[(i + step).min(*need as usize)] += x * q;
                        }
                    }
                }
            }
            kill = kill.max(odds[*need as usize]);
        }
        let worth = dealt + life * kill;
        if best.as_ref().is_none_or(|(v, _)| worth > *v) {
            best = Some((worth, aim));
        }
    }
    best.map(|(_, a)| a)
}

/// The places whose loss destroys this 'Mech and the damage each still takes from `side`: the center torso, the head, and a side torso that holds
/// enough of the engine (an XL engine).
fn vital_places(b: &Battle, target: UnitId, side: &str) -> Vec<(String, i64)> {
    let m = &b.units[target];
    let mut out = Vec::new();
    for (place, l) in m.locations.iter() {
        if l.destroyed {
            continue;
        }
        let engine = m.crits.get(place).map_or(0, |s| s.iter().filter(|x| matches!(x, crate::equipment::Slot::Name(n) if n == "Engine")).count() as i64);
        // the loss of any location is the loss of a vehicle (TW p.193)
        if m.vehicle().is_none() && place != "Center Torso" && place != "Head" && (engine == 0 || m.engine_hits + engine < crate::mech_state::engine_hits_to_destroy(m)) {
            continue;
        }
        let armor = if side == "rear" { l.rear_armor.unwrap_or(l.armor) } else { l.armor };
        out.push((place.clone(), (armor.f().max(0.0) + l.structure.f()).ceil().max(1.0) as i64));
    }
    out
}
