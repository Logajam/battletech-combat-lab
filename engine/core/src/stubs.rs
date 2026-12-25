// Translated from INTEGRATION__stubs.py (session 22): the placeholder decisions, loud and counted. Stage 4 part: those
// that do not need the weapon-profile / fire-mode types (munition choice, rate of fire come with stage 5).
use crate::battle::{Battle, UnitId};

/// Start the battle with this PPC's capacitor charged? Knob: STUB_CAPACITOR_START.
pub fn stub_capacitor_start(b: &mut Battle, mech_name: &str, ppc_name: &str) -> bool {
    let on = b.cfg.s("STUB_CAPACITOR_START") == "charged";
    b.warn_stub("capacitor_start", &format!("{}: {} capacitor starts {}", mech_name, ppc_name, if on { "charged" } else { "empty" }));
    on
}

/// Start the battle with this bombast laser charged (Core p.185 allows it)? Knob: STUB_BOMBAST_START (the owner, 2026-12-10: yes).
pub fn stub_bombast_start(b: &mut Battle, mech_name: &str, laser_name: &str) -> bool {
    let on = b.cfg.has("STUB_BOMBAST_START") && b.cfg.s("STUB_BOMBAST_START") == "charged"; // a frozen scenario saved before the knob lacks it: uncharged
    b.warn_stub("bombast_start", &format!("{}: {} starts {}", mech_name, laser_name, if on { "charged" } else { "uncharged" }));
    on
}

/// Charge this PPC's capacitor instead of firing it this turn? Knob: STUB_CAPACITOR_CHARGE.
pub fn stub_capacitor_charge(b: &mut Battle, mech_name: &str, ppc_name: &str) -> bool {
    if let Some(c) = b.player.unit(mech_name) {
        return c.charge.contains(ppc_name); // the person's choice (Charge mode on the weapon)
    }
    let on = b.cfg.s("STUB_CAPACITOR_CHARGE") == "when_idle";
    b.warn_stub("capacitor_charge", &format!("{}: {} the {} capacitor", mech_name, if on { "charge" } else { "leave empty" }, ppc_name));
    on
}

/// Use MASC / supercharger / radical heat sinks this turn? Knob: STUB_ESCALATING_USE.
pub fn stub_escalating_use(b: &mut Battle, mech_name: &str, label: &str, cycle_on: bool, warn: bool) -> bool {
    if let Some(on) = b.player.unit(mech_name).and_then(|c| c.escalating.get(label)) {
        return *on; // the person's switch
    }
    if b.player.is_player(mech_name) {
        return false; // a person's unit uses MASC / radical sinks only when the person says so
    }
    let policy = b.cfg.s("STUB_ESCALATING_USE").to_string();
    let used = if policy == "cycle" { cycle_on } else { policy == "always" };
    if warn {
        b.warn_stub("escalating_use", &format!("{}'s {}: {} this turn (policy {})", mech_name, label, if used { "used" } else { "not used" }, policy));
    }
    used
}

/// Declare torso spikes for a charge? Knob: STUB_CHARGE_SPIKES.
pub fn stub_charge_spikes(b: &mut Battle, mech_name: &str, clusters: i64) -> bool {
    // a person's spikes (and lances) always count in a charge (the owner, 2026-12-12: "Spikes and Lances are applied to Charges automatically")
    if b.player.is_player(mech_name) {
        return true;
    }
    let used = b.cfg.b("STUB_CHARGE_SPIKES");
    b.warn_stub("charge_spikes", &format!("{}'s {} torso spike cluster(s): {} in the charge", mech_name, clusters, if used { "used" } else { "not used" }));
    used
}

/// Activate a vibroblade for this attack? Knob: STUB_VIBROBLADE.
pub fn stub_vibroblade(b: &mut Battle, mech_name: &str, blade: &str, warn: bool) -> bool {
    if let Some(on) = b.player.unit(mech_name).and_then(|c| c.vibro) {
        return on;
    }
    let on = b.cfg.s("STUB_VIBROBLADE") == "on";
    if warn {
        b.warn_stub("vibroblade", &format!("{}'s {}: {}", mech_name, blade, if on { "activated" } else { "not activated" }));
    }
    on
}

/// Raise a shield this phase? Returns the arm to raise, or None. Knob: STUB_RAISE_SHIELD.
pub fn stub_raise_shield(b: &mut Battle, mech_name: &str, phase: &str, arms: &[String]) -> Option<String> {
    let arm = if b.cfg.s("STUB_RAISE_SHIELD") == "always" && !arms.is_empty() { Some(arms[0].clone()) } else { None };
    let what = match &arm {
        Some(a) => format!("raises its {} shield", a),
        None => "keeps its shield lowered".to_string(),
    };
    b.warn_stub("raise_shield", &format!("{} ({}): {}", mech_name, phase, what));
    arm
}

/// End Phase: swap the pilot and the command console's warrior? Knob: STUB_CONSOLE_SWAP.
pub fn stub_console_swap(b: &mut Battle, mech_name: &str, pilot_hits: i64, secondary_hits: i64, pilot_out: bool) -> bool {
    // a person's choice from the Weapons tab: the warrior they named pilots (unless that one is out, then the swap happens by need)
    if let Some(want) = b.player.unit(mech_name).and_then(|c| c.console_pilot.clone()) {
        let b_now = b.units.iter().find(|m| m.side_name.as_deref() == Some(mech_name)).is_some_and(|m| m.console_b_pilots);
        if (want == "B") != b_now && secondary_hits < 6 {
            return true;
        }
        if !pilot_out {
            return false;
        }
    }
    let swap = b.cfg.s("STUB_CONSOLE_SWAP") == "when_needed" && (pilot_out || pilot_hits > secondary_hits) && secondary_hits < 6;
    b.warn_stub(
        "console_swap",
        &format!("{}: pilot {} hits{}, console {} - {}", mech_name, pilot_hits, if pilot_out { " (out)" } else { "" }, secondary_hits, if swap { "swap" } else { "no swap" }),
    );
    swap
}

/// Switch the Blue Shield on? Asked at the start and each End Phase. Knob: STUB_BLUE_SHIELD.
pub fn stub_blue_shield(b: &mut Battle, mech_name: &str, when: &str) -> bool {
    if let Some(on) = b.player.unit(mech_name).and_then(|c| c.blue_shield) {
        return on;
    }
    let on = b.cfg.s("STUB_BLUE_SHIELD") == "on";
    b.warn_stub("blue_shield", &format!("{} ({}): Blue Shield {}", mech_name, when, if on { "on" } else { "off" }));
    on
}

/// Fire TAG at the enemy this turn? Knob: STUB_FIRE_TAG.
pub fn stub_fire_tag(b: &mut Battle, mech_name: &str, useful: bool) -> bool {
    let policy = b.cfg.s("STUB_FIRE_TAG").to_string();
    let fire = policy == "always" || (policy == "when_useful" && useful);
    b.warn_stub("fire_tag", &format!("{}: {} TAG ({})", mech_name, if fire { "fires" } else { "holds" }, if useful { "useful" } else { "nothing uses it" }));
    fire
}

/// Does this unit spot for indirect fire this turn, and does it also fire? Knob: STUB_SPOT (default "never": the owner,
/// 2026-11-20, "who told those units to spot? The logic for it is supposed to be being built elsewhere"; "when_useful":
/// spot the enemy it sees that the most friends can't see but could hit indirectly (nearest first), and keep firing).
/// A STUB for EVERY bot today; Princess / CASPAR get MegaMek's own rule (FireControl.getSpotAction; PROJECT_MAP backlog
/// B), Hydra plans its own (`hydra::choose_spot`, 2026-11-21), Gladiator keeps this until it learns to weigh it (the owner,
/// 2026-11-20: stub markers for what they can't do yet). Returns (target, also fires).
pub fn stub_spot(b: &mut Battle, u: UnitId) -> Option<(UnitId, bool)> {
    // a settings file from before spotting (session 30) has no key: the default
    let policy = if b.cfg.has("STUB_SPOT") { b.cfg.s("STUB_SPOT").to_string() } else { "never".to_string() };
    if policy == "never" {
        return None;
    }
    if policy != "when_useful" {
        panic!("Unknown STUB_SPOT {:?}", policy);
    }
    let mut c = crate::spotting::spot_candidates(b, u);
    if c.is_empty() {
        return None;
    }
    c.sort_by(|x, y| y.1.cmp(&x.1).then(x.2.cmp(&y.2)));
    let target = c[0].0;
    let (name, tname) = (b.units[u].side_name.clone().unwrap_or_default(), b.units[target].side_name.clone().unwrap_or_default());
    b.warn_stub("spot", &format!("{}: spots {} for {} friend(s) without line of sight, and fires", name, tname, c[0].1));
    Some((target, true))
}

/// The secondary targets a unit fires at after its primary (split fire, Core p.64), in order. Knob: STUB_SPLIT_FIRE
/// (default "never": MegaMek's Princess / CASPAR fire an ordinary 'Mech at one target, and Gladiator / Hydra don't know how
/// to split fire yet - the owner 2026-11-20; "spare_weapons": every other enemy it can see, nearest first, each offered the
/// weapons not yet used - a crude placeholder).
pub fn stub_split_fire(b: &mut Battle, attacker: UnitId, primary: UnitId) -> Vec<UnitId> {
    let policy = if b.cfg.has("STUB_SPLIT_FIRE") { b.cfg.s("STUB_SPLIT_FIRE").to_string() } else { "never".to_string() };
    match policy.as_str() {
        "never" => Vec::new(),
        "spare_weapons" => {
            let mut c: Vec<(i64, UnitId)> = crate::forces::enemies_of(b, attacker)
                .into_iter()
                .filter(|&e| e != primary && b.units[e].hex.is_some())
                .filter_map(|e| crate::forces::distance(b, attacker, e).map(|d| (d, e)))
                .collect();
            c.sort();
            let out: Vec<UnitId> = c.into_iter().map(|(_, e)| e).collect();
            if !out.is_empty() {
                let n = b.units[attacker].side_name.clone().unwrap_or_default();
                b.warn_stub("split_fire", &format!("{}: offers its spare weapons to {} more target(s)", n, out.len()));
            }
            out
        }
        o => panic!("Unknown STUB_SPLIT_FIRE {:?}", o),
    }
}

/// Offer a distant artillery shot (Arrow IV / Thumper / Sniper at 18+ hexes, landing next turn; p.182)? Knob:
/// STUB_DISTANT_ARTILLERY (default "never": the bots' own artillery targeting is built elsewhere - Princess / CASPAR from
/// MegaMek's ArtilleryTargetingControl, which Hydra borrows (2026-11-21); Gladiator has none yet, the owner 2026-11-20; "at_target": offer it at the
/// target's hex now, valued as if the target were still there next turn - a crude placeholder).
pub fn stub_distant_artillery(b: &mut Battle, attacker: UnitId, target: UnitId) -> bool {
    if b.player.is_player(&b.units[attacker].side_name.clone().unwrap_or_default()) {
        return true; // a person's unit is offered the distant shot; the person picks the hex or declines
    }
    let policy = if b.cfg.has("STUB_DISTANT_ARTILLERY") { b.cfg.s("STUB_DISTANT_ARTILLERY").to_string() } else { "never".to_string() };
    match policy.as_str() {
        "never" => false,
        "at_target" => {
            let (n, t) = (b.units[attacker].side_name.clone().unwrap_or_default(), b.units[target].side_name.clone().unwrap_or_default());
            b.warn_stub("distant_artillery", &format!("{}: offers a distant artillery shot at {}'s hex (valued as if it stays)", n, t));
            true
        }
        o => panic!("Unknown STUB_DISTANT_ARTILLERY {:?}", o),
    }
}

/// TAG the enemy 'Mech or the ground it stands on? Knob: STUB_TAG_AIM. Returns "mech" or "hex".
pub fn stub_tag_aim(b: &mut Battle, mech_name: &str, tn_mech: Option<i64>, tn_hex: Option<i64>) -> &'static str {
    let policy = b.cfg.s("STUB_TAG_AIM").to_string();
    let aim = if tn_mech.is_none() || (policy == "hex" && tn_hex.is_some()) {
        "hex"
    } else if policy == "easier" && tn_hex.is_some() && tn_hex.unwrap() < tn_mech.unwrap() {
        "hex"
    } else {
        "mech"
    };
    let opt = |o: Option<i64>| o.map_or("None".to_string(), |n| n.to_string());
    b.warn_stub("tag_aim", &format!("{}: TAG the {} (needs mech {}, hex {}; policy {})", mech_name, if aim == "hex" { "ground" } else { "Mech" }, opt(tn_mech), opt(tn_hex), policy));
    aim
}

/// This weapon's shots per ton isn't in equipment.json: its ammo is unlimited. Warns each time it fires.
pub fn stub_ammo_data(b: &mut Battle, mech_name: &str, weapon_name: &str) {
    b.warn_stub("ammo_data", &format!("{}'s {} fired with unlimited ammo (no shots-per-ton data)", mech_name, weapon_name));
}

/// A 'Mech mortar carries a round TO:AUE pp.185-187 describes that is not built (anti-personnel, flare, semi-guided, smoke): it fires as shaped charge.
pub fn stub_mortar_round(b: &mut Battle, mech_name: &str, weapon_name: &str, munition: &str) {
    b.warn_stub("mortar_round", &format!("{}'s {} carries {} mortar rounds, which are not built: fired as shaped charge (armor-piercing)", mech_name, weapon_name, munition));
}

/// Which ammo bin explodes from heat among the tied ones: a seeded random pick. `tied`: (location, bin name) pairs;
/// returns the index picked.
pub fn stub_heat_explosion_bin(b: &mut Battle, mech_name: &str, tied: &[(String, String)], damage_value: i64, unknown_names: &[String]) -> usize {
    let pick = (b.pick_number(tied.len() as i64) - 1) as usize;
    let mut notes: Vec<String> = Vec::new();
    if !unknown_names.is_empty() {
        let mut names: Vec<String> = unknown_names.to_vec();
        names.sort();
        names.dedup();
        notes.push(format!("unknown damage value for {} (counted as 0)", crate::damage_resolution::py_str_list(&names)));
    }
    if tied.len() > 1 {
        notes.push(format!("{} bins tie at damage value {} and shots left; controller's choice made at random", tied.len(), damage_value));
    }
    b.warn_stub("heat_explosion_bin", &format!("{}: {} -> {} in {}", mech_name, notes.join("; "), tied[pick].1, tied[pick].0));
    pick
}

fn round9(x: f64) -> f64 {
    format!("{:.9}", x).parse().unwrap()
}

/// Which ammunition kind / guidance / Apollo mode `weapon` fires. Knob: STUB_MUNITION_POLICY.
pub fn stub_munition_choice(b: &mut Battle, mech_name: &str, weapon: usize, unit: usize, options: &[(crate::fire_modes::ShotPlan, f64)], warn: bool) -> crate::fire_modes::ShotPlan {
    let policy = b.cfg.s("STUB_MUNITION_POLICY").to_string();
    let plain = |p: &crate::fire_modes::ShotPlan| (p.munition() == "standard" || p.munition() == "homing") && (p.kind.is_empty() || p.kind == "standard");
    let plan = if policy == "random" {
        let k = b.pick_number(options.len() as i64) as usize;
        options[k - 1].0.clone()
    } else if policy == "standard" {
        options.iter().find(|(p, _)| plain(p)).map_or(options[0].0.clone(), |(p, _)| p.clone())
    } else {
        let mut best = &options[0];
        for o in &options[1..] {
            let (kb, ko) = ((round9(best.1), plain(&best.0)), (round9(o.1), plain(&o.0)));
            if ko > kb {
                best = o;
            }
        }
        best.0.clone()
    };
    if warn {
        let wname = b.units[unit].items[weapon].name.clone();
        let shown: Vec<String> = options.iter().map(|(p, v)| format!("{} {}", if p.note().is_empty() { p.munition().to_string() } else { p.note() }, crate::pyfmt::Fx(*v, 2))).collect();
        let to = if plan.note().is_empty() { plan.munition().to_string() } else { plan.note() };
        b.warn_stub("munition_choice", &format!("{}'s {}: {} -> {} (policy {})", mech_name, wname, shown.join(", "), to, policy));
    }
    plan
}

/// Shots an Ultra / Rotary AC fires ([(shots, expected damage)]). Knob: STUB_RATE_OF_FIRE.
pub fn stub_rate_of_fire(b: &mut Battle, mech_name: &str, unit: usize, weapon: usize, priced: &[(i64, f64)], warn: bool) -> i64 {
    let policy = b.cfg.s("STUB_RATE_OF_FIRE").to_string();
    let shots = if policy == "single" {
        priced[0].0
    } else if policy == "greedy" {
        let mut best = priced[0];
        for o in &priced[1..] {
            // key (round(value, 9), -shots): the larger wins, first of equals
            if (round9(o.1), -o.0 as f64) > (round9(best.1), -best.0 as f64) {
                best = *o;
            }
        }
        best.0
    } else {
        priced[priced.len() - 1].0
    };
    if warn {
        let wname = b.units[unit].items[weapon].name.clone();
        b.warn_stub("rate_of_fire", &format!("{}'s {}: {} rates possible -> {} shot{} (policy {})", mech_name, wname, priced.len(), shots, if shots > 1 { "s" } else { "" }, policy));
    }
    shots
}

/// Try to unjam a jammed Rotary AC this turn. Knob: STUB_UNJAM (never while prone).
pub fn stub_unjam(b: &mut Battle, mech_name: &str, weapon_name: &str, prone: bool) -> bool {
    if b.player.is_player(mech_name) {
        return !prone && b.player.unit(mech_name).is_some_and(|c| c.unjam.contains(weapon_name));
    }
    let attempt = b.cfg.get("STUB_UNJAM").as_bool().unwrap_or_else(|| b.cfg.get("STUB_UNJAM").as_i64().unwrap_or(0) != 0) && !prone;
    b.warn_stub("unjam", &format!("{}'s {} is jammed -> {}", mech_name, weapon_name, if attempt { "tries to unjam" } else { "stays jammed" }));
    attempt
}

/// Makes weapon_selection's silent skip of weapons with null damage / heat / range loud. They never fire.
pub fn stub_unconfirmed_weapon_data(b: &mut Battle, u: usize) {
    for w in crate::damage_resolution::get_weapons(&b.units[u]) {
        if crate::fire_modes::has_profile(b, u, w) {
            continue;
        }
        let it = &b.units[u].items[w];
        let mut missing: Vec<&str> = Vec::new();
        if it.damage_per_shot.is_none() {
            missing.push("damage_per_shot");
        }
        if it.heat.is_none() {
            missing.push("heat");
        }
        if it.weapon_range.is_none() {
            missing.push("weapon_range");
        }
        if !missing.is_empty() {
            let line = format!("{}'s {} can't fire - null {}", b.units[u].side_name.clone().unwrap_or_default(), it.name, missing.join(", "));
            b.warn_stub("unconfirmed_weapon_data", &line);
        }
    }
}

/// A vehicle's Weapon Destroyed result (TW p.195): which weapon goes. The vehicle's own player gives up the weakest, the attacker takes the
/// strongest (by damage a shot; equal: the first mounted).
pub fn stub_weapon_destroyed(b: &mut Battle, u: usize, pool: &[usize], own: bool) -> usize {
    let worth = |w: usize| crate::expected_damage::expected_damage_per_hit(b, u, w, 0).map_or(0.0, |d| d.f());
    let mut best = (pool[0], worth(pool[0]));
    for &w in &pool[1..] {
        let v = worth(w);
        if (own && v < best.1) || (!own && v > best.1) {
            best = (w, v);
        }
    }
    let line = format!("{}'s {} is given up by {}", b.units[u].side_name.clone().unwrap_or_default(), b.units[u].items[best.0].name, if own { "its own player (the weakest)" } else { "the attacker (the strongest)" });
    b.warn_stub("weapon_destroyed", &line);
    best.0
}

/// Does a vehicle's crew spend this Weapon Attack Phase clearing a stuck turret or a malfunction (TW pp.195-196)? Yes when what it could fire
/// now, at the enemies its weapons bear on, is worth less than half of all it carries in working order.
pub fn stub_clear_jam(b: &mut Battle, u: usize) -> bool {
    let weapons: Vec<usize> = crate::damage_resolution::get_weapons(&b.units[u]).into_iter().filter(|w| crate::vehicle_crits::weapon_works(&b.units[u], *w)).collect();
    let worth: Vec<(usize, f64)> = weapons.iter().map(|w| (*w, crate::expected_damage::expected_damage_per_hit(b, u, *w, 0).map_or(0.0, |d| d.f()))).collect();
    let all: f64 = worth.iter().map(|x| x.1).sum();
    let team = b.units[u].team.clone();
    let foes: Vec<usize> = (0..b.units.len()).filter(|f| b.units[*f].team != team && !b.units[*f].destroyed && b.units[*f].hex.is_some()).collect();
    let mut best: f64 = 0.0;
    for f in foes {
        if b.units[u].hex.is_none() {
            break;
        }
        if let Some((tns, _, _)) = crate::attack_resolution::weapon_attack_tns(b, u, f, &weapons, false) {
            best = best.max(tns.iter().filter(|(_, tn)| *tn <= 12).map(|(w, _)| worth.iter().find(|x| x.0 == *w).map_or(0.0, |x| x.1)).sum());
        }
    }
    let clears = all > 0.0 && best < all / 2.0;
    let line = format!("{}: {:.1} of {:.1} damage can be fired now -> {}", b.units[u].side_name.clone().unwrap_or_default(), best, all, if clears { "clears the jam" } else { "fires on" });
    b.warn_stub("clear_jam", &line);
    clears
}
