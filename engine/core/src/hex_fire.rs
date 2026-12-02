// Firing at a hex (a person's choice; Daniel, 2026-12-02: "being able to fire, and maybe an effect happening with the right
// weapons"). A bot never fires at a hex. The weapons that can: an Arrow IV launcher (artillery, Core p.182) with standard,
// smoke, inferno or thunder rounds, and an LRM launcher of class 10+ loaded with thunder missiles (p.193). Each is a Ranged
// Attack Phase shot of its own, resolved at once, before the person picks the unit targets: the weapon is then spent for the
// phase (its to-hit rolls, ammunition and heat are taken here and the normal declaration skips it).
//
//   TO HIT: Gunnery + the attacker's movement and heat modifiers and firing conditions; an Arrow IV adds +4 and nothing for
//     range or target (p.182); a thunder missile attacks the hex as an immobile target (-4) with its ordinary range modifier
//     (p.193). A distant Arrow IV shot (18+ hexes, lands next turn) is not offered here: only 7-17 hexes; the launcher must
//     have the hex in its firing arc.
//   MISS: the round scatters, half the Margin of Failure in hexes rounded up, on the Scatter Diagram, held inside the firing
//     arc (as artillery.rs and `attack_resolution::resolve_area_miss` do for a shot at a unit).
//   EFFECT: a standard Arrow IV round: 20 area-effect damage to every unit in the hex and 10 in the hexes next to it, friend or
//     foe (pp.182-183); smoke, inferno and thunder: `hex_munitions::land`.
use crate::battle::{Battle, UnitId};
use crate::equipment::ItemId;
use crate::fire_modes::{self, ShotPlan};
use crate::hex_geometry;
use crate::los::hex_distance;
use crate::weapon_profiles as wp;

/// A person's shot at a hex.
#[derive(Clone, Debug, PartialEq)]
pub struct HexShot {
    pub weapon: ItemId,
    /// the hex label
    pub hex: String,
    pub munition: String,
}

/// One weapon-and-round the unit could fire at a hex now.
#[derive(Clone, Debug)]
pub struct HexOption {
    pub weapon: ItemId,
    pub name: String,
    pub munition: String,
    pub min: i64,
    pub max: i64,
    pub plan: ShotPlan,
}

fn label_of(m: &str) -> &'static str {
    match m {
        "smoke" => "smoke",
        "inferno_iv" => "inferno",
        "thunder" => "thunder (minefield)",
        _ => "standard",
    }
}

/// Everything `attacker` could fire at a hex this phase.
pub fn options(b: &mut Battle, attacker: UnitId) -> Vec<HexOption> {
    let mut out = Vec::new();
    if b.is_destroyed(attacker) || b.units[attacker].shutdown || b.units[attacker].charging.is_some() || b.units[attacker].dfa.is_some() {
        return out;
    }
    let Some((_, mut unavailable, _)) = crate::attack_resolution::firing_conditions(b, attacker) else { return out };
    unavailable.extend(crate::ammo::unavailable_weapons(&b.units[attacker]));
    unavailable.extend(fire_modes::jammed_ids(&b.units[attacker]));
    unavailable.extend(crate::attack_resolution::shielded_weapon_ids(&b.units[attacker]));
    unavailable.extend(b.hex_fired.iter().filter(|(u, _)| *u == attacker).map(|(_, w)| *w));
    for w in crate::damage_resolution::get_weapons(&b.units[attacker]) {
        if unavailable.contains(&w) {
            continue;
        }
        let name = b.units[attacker].items[w].name.clone();
        let kinds = fire_modes::bin_kinds(&b.units[attacker], w);
        if wp::is_arrow(b, attacker, w) {
            let (lo, hi) = wp::ARROW_RANGE;
            for (m, kind) in kinds {
                if !kind.is_empty() || !matches!(m.as_str(), "standard" | "smoke" | "inferno_iv" | "thunder") {
                    continue;
                }
                let plan = if m == "standard" { ShotPlan::with_kind("artillery") } else { ShotPlan { guidance: crate::electronics::control_for(b, attacker, w, attacker, &m), ..ShotPlan::with_kind("artillery") } };
                out.push(HexOption { weapon: w, name: name.clone(), munition: m, min: lo, max: hi, plan });
            }
        } else if kinds.iter().any(|(m, k)| m == "thunder" && k.is_empty()) && b.units[attacker].items[w].rack_size.unwrap_or(0) >= 10 {
            let range = b.units[attacker].items[w].weapon_range.clone();
            let Some(r) = range else { continue };
            let plan = ShotPlan { guidance: crate::electronics::control_for(b, attacker, w, attacker, "thunder"), ..ShotPlan::with_kind("artillery") };
            out.push(HexOption { weapon: w, name, munition: "thunder".into(), min: r.min.unwrap_or(0).max(1), max: r.long, plan });
        }
    }
    out
}

/// The hexes this option can be fired at: on the board, in range, in the launcher's firing arc.
pub fn reachable(b: &Battle, attacker: UnitId, o: &HexOption) -> Vec<String> {
    let Some(a_xy) = b.units[attacker].hex.as_deref().and_then(|h| hex_geometry::parse_hex_label(h).ok()) else { return Vec::new() };
    let mut out: Vec<String> = b
        .board
        .hexes
        .keys()
        .filter(|l| hex_geometry::parse_hex_label(l).is_ok_and(|p| (o.min..=o.max).contains(&hex_distance(a_xy, p)) && crate::attack_resolution::in_firing_arc(b, attacker, o.weapon, p)))
        .cloned()
        .collect();
    out.sort();
    out
}

/// The option as the page shows it, with the hexes it can reach.
pub fn option_json(b: &Battle, attacker: UnitId, o: &HexOption) -> serde_json::Value {
    serde_json::json!({"weapon": o.weapon, "name": o.name, "munition": o.munition, "round": label_of(&o.munition), "min": o.min, "max": o.max, "hexes": reachable(b, attacker, o)})
}

/// Fire `shot` (already checked against `options`); returns the weapon heat to add to the unit's Heat Phase.
pub fn resolve(b: &mut Battle, attacker: UnitId, shot: &HexShot) -> i64 {
    let a_name = b.units[attacker].side_name.clone().unwrap_or_default();
    let Some(opt) = options(b, attacker).into_iter().find(|o| o.weapon == shot.weapon && o.munition == shot.munition) else {
        b.log(format!("  [Ranged] {}: that weapon cannot fire at a hex now - ignored.", a_name));
        return 0;
    };
    let (Some(a_xy), Ok(impact)) = (b.units[attacker].hex.as_deref().and_then(|h| hex_geometry::parse_hex_label(h).ok()), hex_geometry::parse_hex_label(&shot.hex)) else { return 0 };
    let label = shot.hex.clone();
    let dist = hex_distance(a_xy, impact);
    if !b.board.hexes.contains_key(&label) || dist < opt.min || dist > opt.max || !crate::attack_resolution::in_firing_arc(b, attacker, shot.weapon, impact) {
        b.log(format!("  [Ranged] {}: hex {} is out of range or arc for {} - no shot.", a_name, label, opt.name));
        return 0;
    }
    let w = shot.weapon;
    let plan = opt.plan.clone();
    let (cond_mod, ..) = crate::attack_resolution::firing_conditions(b, attacker).unwrap_or((0, Default::default(), String::new()));
    let amm = crate::combat::mode_to_amm(&b.units[attacker].move_mode);
    let mut tn = b.units[attacker].gunnery + amm + b.units[attacker].heat_fire_modifier + cond_mod + plan.tn();
    if plan.thunder_missile() {
        tn += fire_modes::range_mod(b, attacker, w, &plan, dist).unwrap_or(0);
    }
    let note = ammo_note(b, attacker, w, &shot.munition);
    let heat = fire_modes::heat(b, attacker, w, &plan);
    b.hex_fired.push((attacker, w));
    b.log(format!("  [Ranged] {} fires {} ({} round{}) at hex {} ({} hexes): needs {}.", a_name, opt.name, label_of(&shot.munition), note, label, dist, tn));
    let roll = b.roll_2d6();
    let land_at = if roll >= tn {
        b.log(format!("    Rolled {} - HIT: the round lands on {}.", roll, label));
        Some(impact)
    } else {
        let mof = tn - roll;
        let steps_wanted = -((-mof).div_euclid(2));
        let direction = b.pick_number(6) - 1;
        let arc = crate::artillery::arc_steps(b, attacker, w, impact);
        let steps = steps_wanted.min(arc[direction as usize]);
        let (dx, dy) = hex_geometry::FACING_DELTAS[direction as usize];
        let land = (impact.0 + dx * steps, impact.1 + dy * steps);
        let l = hex_geometry::hex_label(land.0, land.1).ok();
        let on_board = l.as_ref().is_some_and(|l| b.board.hexes.contains_key(l));
        b.log(format!(
            "    Rolled {} - missed by {}: scatters {} hex{} (direction {}){} to {}{}.",
            roll, mof, steps, if steps == 1 { "" } else { "es" }, direction + 1,
            if steps < steps_wanted { ", held by the firing arc" } else { "" },
            l.clone().unwrap_or_else(|| "off the board".into()),
            if on_board { "" } else { " - no effect" }
        ));
        if on_board { Some(land) } else { None }
    };
    if let Some(at) = land_at {
        if shot.munition == "standard" {
            let dmg = wp::arrow_damage(b, attacker, w);
            let splash = wp::splash(b, attacker, w);
            crate::artillery::area_strike(b, a_xy, at, dmg, splash, None);
        } else {
            crate::hex_munitions::land(b, attacker, w, &shot.munition, at);
        }
    }
    heat
}

/// Spend one round (the bin's log note, with a leading comma, or nothing).
fn ammo_note(b: &mut Battle, attacker: UnitId, w: ItemId, munition: &str) -> String {
    let note = crate::ammo::take(b, attacker, w, Some(munition), None).0;
    if note.is_empty() { String::new() } else { format!(", {}", note) }
}
