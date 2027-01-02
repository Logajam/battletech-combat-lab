// A HEX AS A TARGET OF THE RANGED ATTACK PHASE (a person's choice; P20, the owner 2026-12-03). It replaces the separate "fire at a hex?" question
// (hex_fire.rs, 2026-12-02), which the owner ruled the wrong shape: "Firing at a hex is not a unique and separate action. It happens during the
// firing phase. You target the hex, and fire at it with weapons." Of the bots only Hydra targets a hex, with its
// artillery (hydra.rs `shell_hex`, 2026-12-22); every other bot's `aim_of` is its unit target.
// REPLACED, DO NOT BRING BACK the separate question: tombstone T2 in INTEGRATION__KEEPERS.md; keepers K1-K7 pin what this file must keep doing.
//
// THE RULES (Core Rulebook):
//   p.56  WHAT IS A TARGET: a building, an enemy 'Mech or a hex, even if no damage results; every effect of the attack applies (ammunition
//         used, heat made, the secondary-target modifier...). Firing at an empty hex to burn ammunition or build heat is legal.
//   p.58  HEXES AS TARGETS (LOS): the target's line-of-sight level is the hex's own level; a hex next to the target hex intervenes only when
//         it is HIGHER than the target hex (`los::trace_los_to_hex`).
//   p.64  A hex is an immobile target: -4. MULTIPLE TARGETS: a hex may be the primary or a secondary target (+1), as a unit may (split_fire.rs).
//   p.66  HEXES AS TARGETS (terrain): the terrain in the target hex adds nothing; woods, smoke and hills on the line count as usual.
//   p.70  INDIRECT FIRE: a weapon that can fire indirectly may attack a hex it cannot see through a friendly spotter that SPOTS THAT HEX
//         (spotting.rs, `HexSpot`), with the usual indirect modifiers; with no spotter only 'Mech mortars may (TO:AUE p.136).
//   pp.182-183 ARTILLERY: an Arrow IV (and Thumper / Sniper) at 7-17 hexes: Gunnery + 4 + the indirect modifiers if any; no range, no
//         immobile modifier. Artillery cannons: an ordinary attack, never the -4. Area-effect weapons never take the -4. A miss scatters
//         (half the Margin of Failure, rounded up, held inside the firing arc). A distant Arrow IV shot (18+ hexes) is the artillery aim of
//         the weapon grid (princess_artillery / artillery.rs), not this.
//   p.193 THUNDER missiles: target hexes only, -4, ordinary range; a miss scatters as an artillery cannon's shell.
//   p.123 STARTING A FIRE: any weapon that makes HEAT WHEN IT STRIKES A BATTLEMECH (flamers, plasma weapons; inferno missiles count by the
//         missile) may set a flammable hex alight; the hex must be attacked directly. Hits that put 4 heat, or 4 inferno missiles, into the
//         hex in one phase (from any number of attackers) set it on fire at the END of the phase. Flammable: woods, jungle (foliage) and
//         building hexes; ice, mud, snow or swamp make a hex ineligible, except a building. A BUILDING hex (p.136): its Fire Heat per Building
//         Level (1 a class: Light 1 ... Hardened 4) times its levels. NOTE: lasers, PPCs and the like make heat for the FIRER, not on the
//         target, so they light nothing (the book; the owner's first words, "weapons that produce heat", read as the book says).
//   EVERYTHING ELSE that hits a hex does nothing to it: the log says so, and prints no damage ("the ground does not care", the owner).
//
// NOT BUILT: building damage from a shot at a building hex (the engine's buildings are passive terrain); the Rain condition (no weather
// in the engine); rapid fire at a hex (each weapon fires one shot); a capacitor's charged shot at a hex; hidden units (none here).
use crate::arcs::{self, ArcKey};
use crate::attack_resolution::{self as ar, Adjuster, SideReport};
use crate::battle::{Battle, UnitId};
use crate::equipment::ItemId;
use crate::fasthash::HashSet;
use crate::fire_modes::{self, ShotPlan, TnAdjust};
use crate::hex_geometry;
use crate::los::{hex_distance, trace_los_to_hex};
use crate::mech_state::ArcAction;
use crate::split_fire::Aim;
use crate::weapon_profiles as wp;

/// Heat (or inferno missiles) a hex must take in one phase to catch fire (p.123).
pub const FIRE_THRESHOLD: i64 = 4;

/// One attacker's declaration on a hex: everything the weapon rows and the shots need.
#[derive(Clone)]
pub struct HexCtx {
    pub attacker: UnitId,
    pub hex: String,
    pub a_hex: (i64, i64),
    pub t_hex: (i64, i64),
    pub distance: i64,
    pub secondary: bool,
    pub indirect: bool,
    pub spotter: Option<UnitId>,
    /// a 'Mech mortar through a spotter: how much lower its number is when it ignores the spotter and fires alone (indirect +1, no
    /// spotter +2; the hex's own terrain adds nothing, p.66), 0 when the spotter is as good or better (TO:AUE p.136; the owner, 2026-12-03)
    pub mortar_alone: i64,
    /// a 'Mech mortar that SEES the hex (so it fires directly, +3) may still fire through a friend's spot when that gives the lower number
    /// (TO:AUE p.136: the firer chooses; the lower is the better pick; as at a unit, `attack_resolution` `mortar_spot`): by how much lower
    /// (negative), 0 when the direct shot is as good. Soon plan Batch 1 item 3 (the owner: "Mortar at a hex takes its best TN").
    pub mortar_spot: i64,
    pub los_modifier: i64,
    pub amm: i64,
    pub heat_mod: i64,
    /// sensors, prone, spotting, secondary target, own stealth...: the rest of the base number, with its words
    pub other_mod: i64,
    pub cond_note: String,
    /// the base number in its named items (tn_parts.rs), GATOR order
    pub parts: crate::tn_parts::Parts,
    /// the number before the weapon's range band, its own modifiers and the immobile -4
    pub pre_tn: i64,
    pub a_facing: i64,
    pub arc_choices: Vec<(ArcKey, ArcAction)>,
    pub arc_extra: Vec<(ArcKey, ArcAction)>,
    pub unavailable: HashSet<ItemId>,
    /// the firer has partial cover of its own on this line: nothing in a leg fires (Core p.61)
    pub own_cover: bool,
    pub adjust: Adjuster,
    pub dissipation: i64,
    pub other_heat: i64,
    /// the hex holds a BUILDING, which is a target of its own (Core p.56; the owner, 2026-12-19): its Construction Factor, for the log and the page.
    /// The ranged rules for it are applied (adjacent attacks always hit, a cluster weapon rolls its best result); damage to the building itself
    /// is NOT applied yet (buildings are passive terrain in this engine, backlog C2): `shot` says what the hit would do.
    pub building: Option<i64>,
}

/// What a person fires at the hex: the weapons, and a torso twist chosen by hand (hexsides to the right, negative to the left), or
/// `ARM_FLIP` for an arm flip chosen by hand.
#[derive(Clone, Debug, Default)]
pub struct HexChoice {
    pub weapons: Vec<ItemId>,
    pub twist: Option<i64>,
}

/// `HexChoice::twist` = ARM_FLIP: the person chose to FLIP the arms by hand (the page's flip arrow, the owner 2026-12-12; Core p.62). A value no
/// twist can have (twists run -2..=3), so the struct keeps its two fields (the keeper tests build it).
pub const ARM_FLIP: i64 = 99;

/// One way a weapon can fire at a hex: the round (munition and kind) and its plan.
#[derive(Clone, Debug)]
pub struct HexRound {
    pub munition: String,
    pub kind: String,
    pub plan: ShotPlan,
}

/// What a hit does to the hex, in a word the page shows.
pub fn effect_word(b: &mut Battle, attacker: UnitId, w: ItemId, round: &HexRound) -> &'static str {
    if wp::is_arrow(b, attacker, w) || wp::is_art_cannon(b, attacker, w) {
        return match round.munition.as_str() {
            "smoke" => "smoke",
            "homing" | "copperhead" => "homing",
            "inferno_iv" => "inferno",
            "thunder" => "minefield",
            _ => "area effect",
        };
    }
    if round.munition.starts_with("net:") {
        return "sensor";
    }
    // an iNarc Nemesis pod that hits the hex lies there and draws enemy fire (the owner, 2026-12-12, a forum ruling: electronics.rs `HexPod`)
    if round.munition == "nemesis" && crate::electronics::is_narc(b, attacker, w) {
        return "nemesis pod";
    }
    if round.munition == "airburst" {
        return "area effect";
    }
    if round.plan.thunder_missile() {
        return if round.munition == "mine_clearance" { "clears mines" } else { "minefield" };
    }
    if round.plan.kind == "saturation" {
        return "area effect";
    }
    if fire_modes::is_inferno(&round.plan) || wp::heat_causing(b, attacker, w) {
        return "fire";
    }
    "none"
}

/// The rounds `w` can fire at a hex (one per munition loaded for it), the plain shot for a weapon with no ammunition.
pub fn rounds(b: &mut Battle, attacker: UnitId, w: ItemId) -> Vec<HexRound> {
    let mut out = Vec::new();
    // C3 REMOTE SENSOR LAUNCHER (TO:AUE p.111): one round per network a sensor may be slaved to (c3rs.rs); the grid's mode button picks it
    if crate::c3rs::is_launcher(b, attacker, w) {
        return crate::c3rs::candidates(b, attacker).into_iter().map(|m| HexRound { munition: crate::c3rs::round_name(b, m), kind: String::new(), plan: ShotPlan::plain() }).collect();
    }
    let arrow = wp::is_arrow(b, attacker, w);
    for (m, kind) in fire_modes::bin_kinds(&b.units[attacker], w) {
        let plan = if arrow {
            // homing is a round for a hex like the others (p.190): its payload finds the TAG-designated target when it arrives (artillery.rs `homing_payload`)
            if !kind.is_empty() || !matches!(m.as_str(), "standard" | "smoke" | "inferno_iv" | "thunder" | "homing" | "copperhead") {
                continue;
            }
            if m == "standard" { ShotPlan::with_kind("artillery") } else { ShotPlan { guidance: crate::electronics::control_for(b, attacker, w, attacker, &m), ..ShotPlan::with_kind("artillery") } }
        } else if crate::tac_munitions::is_hex_missile(&m) {
            if m == "thunder" && b.units[attacker].items[w].rack_size.unwrap_or(0) < 10 {
                continue; // under class 10 a thunder rack lays nothing (p.193): shown as standard missiles would be pointless
            }
            ShotPlan { guidance: crate::electronics::control_for(b, attacker, w, attacker, &m), ..ShotPlan::with_kind("artillery") }
        } else if fire_modes::is_mrm(b, attacker, w) && fire_modes::apollo_live(&b.units[attacker], w) {
            // APOLLO SATURATION (Core p.197): a linked MRM in saturation mode is fired at a hex, never a unit (its standard-fire mode is the
            // unit attack); an area-effect attack, so no immobile -4. Standard fire at a hex would only burn ammunition: not offered.
            ShotPlan { guidance: crate::electronics::control_for(b, attacker, w, attacker, &m), kind: "saturation".into(), shots: 1, apollo: true, bracket: String::new() }
        } else {
            ShotPlan { guidance: crate::electronics::control_for(b, attacker, w, attacker, &m), ..ShotPlan::with_kind(&kind) }
        };
        out.push(HexRound { munition: m, kind, plan });
    }
    out
}

/// The Arrow IV launchers of `attacker` that carry homing rounds, when the option HOMING_BLIND_FIRE lets them be fired at a hex no friend spots (p.190).
pub fn blind_homing_weapons(b: &mut Battle, attacker: UnitId) -> Vec<ItemId> {
    if !(b.cfg.has("HOMING_BLIND_FIRE") && b.cfg.b("HOMING_BLIND_FIRE")) {
        return Vec::new();
    }
    let all = crate::damage_resolution::get_weapons(&b.units[attacker]);
    all.into_iter().filter(|&w| wp::is_arrow(b, attacker, w) && rounds(b, attacker, w).iter().any(|r| wp::is_homing_round(&r.munition))).collect()
}

/// The round a person has picked for `w`: the ammunition bin they picked first (the round comes out of that bin), else the weapon grid's mode
/// (by munition name), else the standard round, else the first.
pub fn chosen_round(b: &mut Battle, attacker: UnitId, w: ItemId) -> Option<HexRound> {
    let rs = rounds(b, attacker, w);
    let name = b.units[attacker].side_name.clone().unwrap_or_default();
    let pick = b.player.unit(&name).and_then(|c| c.munition.get(&w).cloned());
    // A PICKED BIN DECIDES THE ROUND, as it does at a unit (fire_modes.rs `decide`). The owner, 2026-12-12: an iNarc aimed at a hex showed Nemesis
    // from the second bin but fired Haywire: the hex shot went by the mode alone, and the ammunition then came from a bin of that mode.
    let from_bin = b.player.unit(&name).and_then(|c| c.bin.get(&w)).copied().and_then(|i| {
        let it = b.units[attacker].items.get(i)?;
        let (m, k) = (it.munition.clone().unwrap_or_else(|| "standard".into()), it.kind.clone().unwrap_or_default());
        rs.iter().find(|r| r.munition == m && r.kind == k).cloned()
    });
    // with no pick, the standard round when there is one (the rounds come in the bins' alphabetical order: homing would come first)
    from_bin
        .or_else(|| pick.and_then(|p| rs.iter().find(|r| r.munition == p).cloned()))
        .or_else(|| rs.iter().find(|r| r.munition == "standard").cloned())
        .or_else(|| rs.into_iter().next())
}

fn xy(label: &str) -> Option<(i64, i64)> {
    hex_geometry::parse_hex_label(label).ok()
}

/// Is the hex in the attacker's forward arc as it stands now (after its declared twist)? (split fire, p.64)
pub fn in_forward_arc(b: &Battle, attacker: UnitId, hex: &str) -> bool {
    let (Some(a), Some(t)) = (b.units[attacker].hex.as_deref().and_then(xy), xy(hex)) else { return false };
    let m = &b.units[attacker];
    let facing = hex_geometry::compass_to_facing(&m.facing).unwrap();
    let key = arcs::key_for(&arcs::arcs_between(a, t), facing, &arcs::current_action(m), &arcs::leg_offsets(m));
    key.torso_arc == arcs::FORWARD || !key.legs_forward.is_empty()
}

/// Everything up to the weapon choice for `attacker` firing at `hex`, or why it cannot. `dry`: nothing is logged.
pub fn prepare(b: &mut Battle, attacker: UnitId, hex: &str, dry: bool) -> Result<HexCtx, String> {
    if b.is_destroyed(attacker) || b.units[attacker].shutdown {
        return Err("shut down: no attacks".into());
    }
    if crate::mech_state::all_crew_unconscious(&b.units[attacker]) {
        return Err("nobody awake in the cockpit: no attacks (p.117)".into());
    }
    let m = &b.units[attacker];
    if m.charging.is_some() || m.dfa.is_some() {
        return Err("charging or in a death from above: no ranged attacks this turn".into());
    }
    if crate::spotting::holds_fire_to_spot(b, attacker) {
        return Err("it spots for indirect fire and holds its own fire".into());
    }
    let a_hex = m.hex.as_deref().and_then(xy).ok_or("not on the board")?;
    let t_hex = xy(hex).ok_or("no such hex")?;
    if !b.board.hexes.contains_key(hex) {
        return Err(format!("hex {} is not on the board", hex));
    }
    if hex_geometry::ground(a_hex) == t_hex {
        return Err("a unit cannot fire at its own hex".into());
    }
    let secondary = crate::split_fire::state_of(b, attacker).is_some_and(|s| s.primary != Aim::Hex(hex.to_string()));
    if secondary {
        if let Some(why) = crate::split_fire::refusal_aim(b, attacker, &Aim::Hex(hex.to_string())) {
            return Err(why);
        }
    }
    let height = ar::los_height(&b.units[attacker]);
    let trace = trace_los_to_hex(a_hex, t_hex, &b.board, height)?;
    let distance = hex_distance(a_hex, t_hex);
    let (mut los_modifier, mut indirect, mut spotter, mut spot_extra) = (trace.result.modifier, false, None, 0);
    let mut only: Option<Vec<ItemId>> = None;
    let mut ind_note = String::new();
    if !trace.result.los {
        // INDIRECT FIRE AT A HEX (p.70): through a friendly unit that spots this hex; with none, only 'Mech mortars (TO:AUE p.136)
        indirect = true;
        if let Some(sp) = crate::spotting::best_hex_spotter(b, attacker, hex) {
            los_modifier = sp.los_modifier;
            spot_extra = sp.extra;
            ind_note = format!("indirect {}", sp.extra);
            spotter = Some(sp.spotter);
            only = Some(crate::spotting::indirect_capable(b, attacker));
        } else {
            let mut capable = crate::advanced_weapons::indirect_weapons(b, attacker);
            // HOMING FIRES AT A HEX NOBODY SEES (Core p.190; the owner, 2026-12-06; option HOMING_BLIND_FIRE, on): an Arrow IV with homing ammunition needs no spotter
            for w in blind_homing_weapons(b, attacker) {
                if !capable.contains(&w) {
                    capable.push(w);
                }
            }
            if capable.is_empty() {
                return Err(format!("no line of sight to hex {} and no friendly unit spots it", hex));
            }
            los_modifier = 0;
            only = Some(capable);
        }
    }
    let mut mortar_spot = 0;
    if !indirect && !crate::advanced_weapons::indirect_weapons(b, attacker).is_empty() {
        if let Some(sp) = crate::spotting::best_hex_spotter(b, attacker, hex) {
            mortar_spot = (sp.los_modifier + sp.extra - los_modifier - crate::advanced_weapons::MORTAR_DIRECT_MODIFIER).min(0);
        }
    }
    let Some((cond_mod, mut unavailable, mut cond_note)) = ar::firing_conditions(b, attacker) else {
        return Err("can't make ranged attacks (sensors destroyed, or prone with no arm to prop on)".into());
    };
    unavailable.extend(crate::ammo::unavailable_weapons(&b.units[attacker]));
    unavailable.extend(crate::infantry_fire::barred(b, attacker, hex));
    unavailable.extend(fire_modes::jammed_ids(&b.units[attacker]));
    unavailable.extend(wp::array_gun_ids(b, attacker));
    unavailable.extend(ar::shielded_weapon_ids(&b.units[attacker]));
    if let Some(s) = crate::split_fire::state_of(b, attacker) {
        unavailable.extend(s.used.iter().copied());
    }
    let all = crate::damage_resolution::get_weapons(&b.units[attacker]);
    for &w in &all {
        // TAG is its own step before the phase; AMS only shoots down missiles
        if crate::tag::is_tag(b, attacker, w) || crate::weapon_rules::is_ams(b, attacker, w) {
            unavailable.insert(w);
        }
    }
    if let Some(ok) = &only {
        for &w in &all {
            if !ok.contains(&w) {
                unavailable.insert(w);
            }
        }
    }
    // the water line (p.62): the hex is ground for this (the engine keeps no target under water but a unit)
    let a_water = crate::water::state(b, attacker);
    let w_locs = ar::weapon_locations(&b.units[attacker]);
    match crate::water::blocked_weapon_ids(&b.units[attacker], &all, &w_locs, a_water, crate::water::GROUND, false) {
        Some(blocked) => unavailable.extend(blocked),
        None => return Err("it can't attack across the water line".into()),
    }
    // leg weapons cannot fire through the hex that gives the firer partial cover (Core p.61)
    if !indirect && trace.own_cover {
        unavailable.extend(ar::leg_weapons(&b.units[attacker]));
    }
    let a_facing = hex_geometry::compass_to_facing(&b.units[attacker].facing).unwrap();
    let pair_arcs = arcs::arcs_between(a_hex, t_hex);
    let options = if secondary { vec![arcs::current_action(&b.units[attacker])] } else { arcs::arc_options(&b.units[attacker], "ranged") };
    let legs = arcs::leg_offsets(&b.units[attacker]);
    let arc_choices = arcs::arc_keys(&pair_arcs, a_facing, &options, &legs);
    let arc_extra: Vec<(ArcKey, ArcAction)> = options.iter().filter(|a| !arc_choices.iter().any(|(_, c)| c == *a)).map(|a| (arcs::key_for(&pair_arcs, a_facing, a, &legs), a.clone())).collect();
    let amm = crate::combat::amm_of(&b.units[attacker], &b.units[attacker].move_mode);
    let heat_mod = b.units[attacker].heat_fire_modifier;
    let own = crate::equipment_systems::own_attack_modifier(&b.units[attacker]);
    let spot_own = crate::spotting::own_attack_modifier(b, attacker);
    let sec_mod = if secondary { crate::split_fire::modifier(b, attacker) } else { 0 };
    let mut add = |what: &str, v: i64| {
        if v != 0 {
            cond_note = if cond_note.is_empty() { format!("{} {}", what, v) } else { format!("{} + {} {}", cond_note, what, v) };
        }
    };
    add("own stealth", own);
    add("spotting", spot_own);
    if !ind_note.is_empty() {
        add("indirect", spot_extra);
    }
    add("secondary target", sec_mod);
    let other_mod = cond_mod + own + spot_own + spot_extra + sec_mod;
    let pre_tn = b.units[attacker].gunnery + amm + los_modifier + heat_mod + other_mod;
    let parts = {
        use crate::tn_parts as tp;
        let mut p: tp::Parts = vec![("gunnery skill".to_string(), b.units[attacker].gunnery)];
        tp::put(&mut p, &tp::you_moved(&b.units[attacker]), amm);
        tp::put(&mut p, "terrain on the line", los_modifier);
        tp::put(&mut p, "your heat", heat_mod);
        tp::put(&mut p, "your own stealth equipment", own);
        let cond = tp::condition_parts(b, attacker);
        p.extend(cond);
        tp::put(&mut p, "you also spotted this turn", spot_own);
        tp::put(&mut p, "indirect fire through a spotter", spot_extra);
        tp::put(&mut p, "secondary target", sec_mod);
        tp::close(p, pre_tn, "other")
    };
    let adjust = ar::with_range_adjuster(
        Adjuster {
            attacker,
            stealth: [("short", 0), ("medium", 0), ("long", 0)],
            size_relief: 0,
            aim: None,
            aim_adjust: 0,
            aim_mobile: false,
            tc: ar::has_targeting_computer(&b.units[attacker]),
            locs: w_locs.into(),
            underwater: None,
            c3: None,
            mortar: 0,
            grapple: 0,
            aes: Default::default(),
        },
        &b.units[attacker],
        a_water,
    );
    let dissipation = crate::mech_state::compute_heat_dissipation(&b.units[attacker]) + crate::water::dissipation_bonus(b, attacker, None);
    let other_heat = crate::heat::other_heat(b, attacker) + if secondary { crate::split_fire::state_of(b, attacker).map_or(0, |s| s.heat) } else { 0 };
    let _ = dry;
    Ok(HexCtx {
        attacker,
        hex: hex.to_string(),
        a_hex,
        t_hex,
        distance,
        secondary,
        indirect,
        spotter,
        mortar_spot,
        mortar_alone: if spotter.is_some() { (crate::advanced_weapons::MORTAR_INDIRECT_MODIFIER - (los_modifier + spot_extra)).min(0) } else { 0 },
        los_modifier,
        amm,
        heat_mod,
        other_mod,
        cond_note,
        parts,
        pre_tn,
        a_facing,
        arc_choices,
        arc_extra,
        unavailable,
        own_cover: !indirect && trace.own_cover,
        adjust,
        dissipation,
        other_heat,
        building: building_cf(b, hex),
    })
}

/// An Arrow IV / Thumper / Sniper plain round at 18+ hexes is the DISTANT shot (p.182: announced now, lands next turn; with no line of sight it still needs a spotter);
/// every other round is as it was.
pub fn effective_round(b: &mut Battle, ctx: &HexCtx, w: ItemId, r: &HexRound) -> HexRound {
    // the 18+ hex rule is the LAUNCHER's (p.182), whatever round it carries (the owner, 2026-12-06: "the artillery does not care what ammo is loaded, only that
    // the round goes down range"): the round travels with the shot and has its own effect when it lands (artillery.rs `land_round`)
    if r.plan.kind == "artillery" && ctx.distance >= crate::artillery::DISTANT_MIN && wp::is_arrow(b, ctx.attacker, w) {
        let kind = wp::artillery_kind(b, ctx.attacker, w).unwrap_or("ARROWIV");
        let mut plan = ShotPlan::with_kind("distant");
        plan.guidance.tn += wp::artillery_extra_tn(kind);
        return HexRound { munition: r.munition.clone(), kind: r.kind.clone(), plan };
    }
    r.clone()
}

/// The number `w` is rolled against with `round` at the hex, or why it cannot fire there (range; not its arcs, which the twist decides).
pub fn weapon_tn(b: &mut Battle, ctx: &HexCtx, w: ItemId, round: &HexRound) -> Result<i64, String> {
    let a = ctx.attacker;
    if ctx.unavailable.contains(&w) {
        return Err("not available".into());
    }
    let round = &effective_round(b, ctx, w, round);
    let plan = &round.plan;
    let arrow = wp::is_arrow(b, a, w);
    if arrow {
        // pp.182: Gunnery + 4 (in plan.tn) + indirect modifiers; no range, target movement or immobile modifier. 7-17 hexes here;
        // a plain round at 18+ is the distant shot (effective_round), which has no upper limit.
        let (lo, hi) = wp::ARROW_RANGE;
        let kind = wp::artillery_kind(b, a, w).unwrap_or("ARROWIV");
        if plan.kind != "distant" && (wp::is_cruise(kind) || !(lo..=hi).contains(&ctx.distance)) {
            return Err(if wp::is_cruise(kind) { format!("a cruise missile flies {}+ hexes", crate::artillery::DISTANT_MIN) } else { format!("an artillery shot at a hex here is {}-{} hexes", lo, hi) });
        }
        if plan.kind == "distant" && ctx.distance > wp::distant_reach(kind) {
            return Err(format!("out of its {} hexes", wp::distant_reach(kind)));
        }
        // a homing round rolls only when it arrives, on a flat 4+ (p.190): that is its number
        if wp::is_homing_round(&round.munition) {
            return Ok(wp::HOMING_TN);
        }
        // a hex nobody sees and no friend spots: only a homing round may go there (HOMING_BLIND_FIRE)
        if ctx.indirect && ctx.spotter.is_none() {
            return Err("no friend spots that hex: only a homing round can be fired there".into());
        }
        return Ok(ctx.pre_tn + plan.tn());
    }
    let Some(rm) = fire_modes::range_mod(b, a, w, plan, ctx.distance) else { return Err("out of range".into()) };
    let bracket = fire_modes::bracket(b, a, w, plan, ctx.distance);
    let mut tn = ctx.pre_tn + rm + ctx.adjust.adjust(b, w, bracket, Some(plan)) + plan.tn();
    // a hex is an immobile target (-4, p.64): already in a thunder missile's plan (p.193); never for area-effect weapons (artillery cannons)
    // airburst mortars never take it either (TO:AUE p.185: "regardless of whether the target is a hex")
    if !plan.thunder_missile() && plan.kind != "saturation" && !wp::is_art_cannon(b, a, w) && round.munition != "airburst" {
        tn += ar::IMMOBILE_TMM;
    }
    // mortars (TO:AUE p.136), as `attack_resolution` does for a unit
    if ctx.indirect && ctx.spotter.is_none() {
        tn += crate::advanced_weapons::MORTAR_INDIRECT_MODIFIER - crate::advanced_weapons::MORTAR_DIRECT_MODIFIER;
    } else if ctx.spotter.is_some() && crate::advanced_weapons::is_mortar(b, a, w) {
        tn -= crate::advanced_weapons::MORTAR_DIRECT_MODIFIER;
        tn += ctx.mortar_alone;
    } else if ctx.mortar_spot < 0 && crate::advanced_weapons::indirect_weapons(b, a).contains(&w) {
        tn += ctx.mortar_spot;
    }
    Ok(tn)
}

/// The number `w` is rolled against with `round` at the hex, in its named items (see `tn_parts`); the same sums as `weapon_tn`.
fn row_parts(b: &mut Battle, ctx: &HexCtx, w: ItemId, round: &HexRound, tn: i64) -> serde_json::Value {
    crate::tn_parts::json(&item_parts(b, ctx, w, round, tn))
}

/// `row_parts` as the list (the combat log writes it as text).
fn item_parts(b: &mut Battle, ctx: &HexCtx, w: ItemId, round: &HexRound, tn: i64) -> crate::tn_parts::Parts {
    use crate::tn_parts as tp;
    let a = ctx.attacker;
    let round = &effective_round(b, ctx, w, round);
    let plan = &round.plan;
    let mut p = ctx.parts.clone();
    if wp::is_homing_round(&round.munition) && wp::is_arrow(b, a, w) {
        return vec![("homing missile: flat number".to_string(), tn)];
    }
    if !wp::is_arrow(b, a, w) {
        let rm = fire_modes::range_mod(b, a, w, plan, ctx.distance).unwrap_or(0);
        let bracket = fire_modes::bracket(b, a, w, plan, ctx.distance);
        let band = match bracket { Some("medium") => crate::combat::RANGE_MOD_MEDIUM, Some("long") => crate::combat::RANGE_MOD_LONG, _ => crate::combat::RANGE_MOD_SHORT };
        tp::put(&mut p, match bracket { Some("medium") => "medium range", Some("long") => "long range", _ => "short range" }, band);
        tp::put(&mut p, "inside the weapon's minimum range", rm - band);
        let mut own: Vec<(String, i64)> = Vec::new();
        ctx.adjust.parts(b, w, bracket, Some(plan), &mut |l, v| own.push((l.to_string(), v)));
        p.extend(own);
        if !plan.thunder_missile() && plan.kind != "saturation" && !wp::is_art_cannon(b, a, w) && round.munition != "airburst" {
            tp::put(&mut p, "a hex is an immobile target", ar::IMMOBILE_TMM);
        }
        // mortars (TO:AUE p.136), as `weapon_tn` does
        if ctx.indirect && ctx.spotter.is_none() {
            tp::put(&mut p, "mortar fired indirectly with no spotter", crate::advanced_weapons::MORTAR_INDIRECT_MODIFIER - crate::advanced_weapons::MORTAR_DIRECT_MODIFIER);
        } else if ctx.spotter.is_some() && crate::advanced_weapons::is_mortar(b, a, w) {
            tp::put(&mut p, "mortar fired through a spotter", ctx.mortar_alone - crate::advanced_weapons::MORTAR_DIRECT_MODIFIER);
        } else if ctx.mortar_spot < 0 && crate::advanced_weapons::indirect_weapons(b, a).contains(&w) {
            tp::put(&mut p, "mortar fired through a spotter (better than its own line)", ctx.mortar_spot);
        }
    }
    tp::put(&mut p, &format!("ammunition: {}", plan.label()), plan.tn());
    tp::close(p, tn, "other")
}

/// The arc action the shot is made with: the twist asked for, else the first that lets every chosen weapon bear, else the one that lets
/// most bear (as a unit target's declaration does).
fn pick_action(b: &Battle, ctx: &HexCtx, weapons: &[ItemId], twist: Option<i64>) -> (ArcKey, ArcAction) {
    if twist == Some(ARM_FLIP) {
        if let Some(c) = ctx.arc_choices.iter().chain(ctx.arc_extra.iter()).find(|(_, a)| a.flip) {
            return c.clone();
        }
    }
    if let Some(t) = twist {
        if let Some(c) = ctx.arc_choices.iter().chain(ctx.arc_extra.iter()).find(|(_, a)| a.twist == t && !a.flip) {
            return c.clone();
        }
    }
    let mut best = (0usize, usize::MAX);
    for (i, (key, _)) in ctx.arc_choices.iter().enumerate() {
        let un = ar::arc_unavailable(&b.units[ctx.attacker], key);
        let lost = weapons.iter().filter(|w| un.contains(w)).count();
        if lost < best.1 {
            best = (i, lost);
        }
    }
    ctx.arc_choices[best.0].clone()
}

/// The weapon rows of the fire screen for a hex (the same fields as a unit target's rows where they mean the same thing).
pub fn weapon_rows(b: &mut Battle, ctx: &HexCtx) -> Vec<serde_json::Value> {
    use serde_json::json;
    let a = ctx.attacker;
    let pname = b.units[a].side_name.clone().unwrap_or_default();
    let mut rows = Vec::new();
    let first_un = ctx.arc_choices.first().map(|(k, _)| ar::arc_unavailable(&b.units[a], k)).unwrap_or_default();
    let any_bears = |b: &Battle, w: ItemId| ctx.arc_choices.iter().any(|(k, _)| !ar::arc_unavailable(&b.units[a], k).contains(&w));
    for w in crate::damage_resolution::get_weapons(&b.units[a]) {
        if crate::tag::is_tag(b, a, w) || crate::weapon_rules::is_ams(b, a, w) {
            continue;
        }
        let (iname, iheat, jammed, rear) = {
            let it = &b.units[a].items[w];
            (it.name.clone(), it.heat, it.jammed == Some(true), it.rear_mounted)
        };
        let rs = rounds(b, a, w);
        let round = chosen_round(b, a, w);
        let (tn, why, heat, effect, bracket) = match &round {
            Some(r) => {
                let t = weapon_tn(b, ctx, w, r);
                let h = fire_modes::heat(b, a, w, &r.plan);
                let e = effect_word(b, a, w, r);
                let br = fire_modes::bracket(b, a, w, &r.plan, ctx.distance);
                (t.as_ref().ok().copied(), t.err(), Some(h), e, br)
            }
            None => (None, Some(if crate::c3rs::is_launcher(b, a, w) { "no C3 network with room for a sensor (or no pod left)".to_string() } else { "no round for it".to_string() }), iheat, "none", None),
        };
        let bears = any_bears(b, w);
        let in_range = tn.is_some() && bears;
        let modes: Vec<serde_json::Value> = if rs.len() > 1 {
            rs.iter().map(|r| json!({"label": r.munition, "selected": round.as_ref().is_some_and(|x| x.munition == r.munition)})).collect()
        } else {
            Vec::new()
        };
        let bins_all = crate::ammo::bins_for(&b.units[a], w);
        let forced = b.player.unit(&pname).and_then(|c| c.bin.get(&w)).copied().filter(|i| bins_all.contains(i));
        // the bin the round now chosen is drawn from (ammo::bin_to_draw, as `take` picks it): the grid names it, not the first live bin of any round
        let drawn = round.as_ref().and_then(|r| crate::ammo::bin_to_draw(b, a, w, Some(r.munition.as_str()), if r.kind.is_empty() { None } else { Some(r.kind.as_str()) }));
        let bins: Vec<serde_json::Value> = bins_all
            .iter()
            .map(|i| {
                let e = &b.units[a].items[*i];
                json!({"id": i, "name": crate::mech_state::loaded_name(e), "loc": crate::ammo::bin_location(&b.units[a], *i), "munition": e.munition, "shots": e.shots_left, "selected": Some(*i) == drawn.or(forced), "chosen": Some(*i) == forced})
            })
            .collect();
        // an Arrow IV has no range table: its bands for the page's rings are the close shot's (minimum 6, 7-17) and the distant shot beyond (p.182)
        let ranges = if wp::is_arrow(b, a, w) {
            let (lo, hi) = wp::ARROW_RANGE;
            Some(json!({"min": lo - 1, "short": hi, "medium": hi, "long": crate::artillery::DISTANT_REACH}))
        } else {
            b.units[a].items[w].weapon_range.as_ref().map(|r| json!({"min": r.min, "short": r.short, "medium": r.medium, "long": r.long}))
        };
        rows.push(json!({"id": w, "name": iname, "loc": ctx.adjust.locs.get(&w), "heat": heat, "ev": 0.0, "tn": tn.map(|t| t.max(crate::weapon_selection::PRE_TN_MIN)), "parts": match (&round, tn) { (Some(r), Some(t)) => row_parts(b, ctx, w, r, t), _ => serde_json::Value::Null },
                         "adj": tn.map(|t| t - ctx.pre_tn), "range": bracket, "damage": serde_json::Value::Null, "rack": b.units[a].items[w].rack_size, "in_range": in_range, "jammed": jammed,
                         "needs_twist": in_range && first_un.contains(&w), "why": if bears { why } else { Some("the hex is outside its firing arc".to_string()) },
                         "effect": effect, "modes": modes, "mode": round.as_ref().map(|r| r.munition.clone()), "rates": [], "shots": serde_json::Value::Null, "bins": bins,
                         "chargeable": false, "charge": false, "rear": rear,
                         "ranges": ranges}));
    }
    rows
}

/// The declaration question's body for a hex (the page's fire screen reads it as it reads a unit target's).
pub fn decl_json(b: &mut Battle, ctx: &HexCtx) -> serde_json::Value {
    use serde_json::json;
    let a = ctx.attacker;
    let rows = weapon_rows(b, ctx);
    let u = &b.units[a];
    let twists: Vec<serde_json::Value> = ctx
        .arc_choices
        .iter()
        .chain(ctx.arc_extra.iter())
        .map(|(key, act)| {
            let mut un = ctx.unavailable.clone();
            un.extend(ar::arc_unavailable(u, key));
            let mut out: Vec<usize> = un.into_iter().collect();
            out.sort_unstable();
            json!({"twist": act.twist, "flip": act.flip, "out": out})
        })
        .collect();
    let breakdown = json!({"gunnery": u.gunnery, "attacker_movement": ctx.amm, "attacker_mode": u.move_mode, "target_movement": 0, "line_of_sight": ctx.los_modifier, "cover": 0,
                           "heat": ctx.heat_mod, "target_prone": 0, "stealth": 0, "other": ctx.other_mod, "base": ctx.pre_tn, "immobile": ar::IMMOBILE_TMM,
                           "secondary": ctx.secondary, "indirect": ctx.indirect, "note": ctx.cond_note});
    json!({"kind": "declaration", "hex_target": ctx.hex, "twists": twists, "unit": a, "name": u.side_name, "target": format!("hex:{}", ctx.hex), "target_name": if ctx.building.is_some() { format!("building in hex {}", ctx.hex) } else { format!("hex {}", ctx.hex) }, "building": ctx.building,
           "distance": ctx.distance, "base_tn": ctx.pre_tn, "breakdown": breakdown, "weapons": rows, "heat": u.current_heat, "move_heat": u.movement_heat,
           "dissipation": ctx.dissipation, "max_heat": u.max_heat, "indirect": ctx.indirect, "secondary": ctx.secondary, "target_hex": ctx.hex,
           "actions": ctx.arc_choices.len(), "aimable": false, "aimed": serde_json::Value::Null})
}

/// Declare and resolve `attacker`'s attack on `hex` (the person's weapons from `bot`). Returns the weapons fired.
pub fn declare(b: &mut Battle, attacker: UnitId, hex: &str, report: &mut SideReport, bot: &mut dyn ar::RangedBot) -> Vec<ItemId> {
    let a_name = b.units[attacker].side_name.clone().unwrap_or_default();
    let ctx = match prepare(b, attacker, hex, false) {
        Ok(c) => c,
        Err(why) => {
            b.log(format!("  [Ranged] {}: no attack on hex {} - {}.", a_name, hex, why));
            return Vec::new();
        }
    };
    let choice = bot.hex_declaration(b, &ctx);
    fire_with(b, &ctx, &choice, report, &mut |b, a, w, c, n, of| bot.homing_target(b, a, w, c, n, of))
}

/// Resolve the shots of `choice` at the hex: ammunition and heat are spent, each weapon rolls to hit, and a hit does what its round does.
pub fn fire(b: &mut Battle, ctx: &HexCtx, choice: &HexChoice, report: &mut SideReport) -> Vec<ItemId> {
    fire_with(b, ctx, choice, report, &mut crate::artillery::nearest_pick)
}

/// `fire`, with `pick` choosing the target of each homing round that finds several (artillery.rs `homing_payload`).
pub fn fire_with(b: &mut Battle, ctx: &HexCtx, choice: &HexChoice, report: &mut SideReport, pick: crate::artillery::HomingPick) -> Vec<ItemId> {
    let attacker = ctx.attacker;
    let a_name = b.units[attacker].side_name.clone().unwrap_or_default();
    let label = ctx.hex.clone();
    let (key, mut action) = pick_action(b, ctx, &choice.weapons, if ctx.secondary { None } else { choice.twist });
    let arc_out = ar::arc_unavailable(&b.units[attacker], &key);
    // the weapons that really fire: chosen, available, bearing with that action, with a round and a number
    let mut shots: Vec<(ItemId, HexRound, i64)> = Vec::new();
    let mut seen: HashSet<ItemId> = HashSet::default();
    for &w in &choice.weapons {
        if !seen.insert(w) || arc_out.contains(&w) {
            continue;
        }
        let Some(r) = chosen_round(b, attacker, w) else { continue };
        let r = effective_round(b, ctx, w, &r);
        if let Ok(tn) = weapon_tn(b, ctx, w, &r) {
            shots.push((w, r, tn));
        }
    }
    if shots.is_empty() || ctx.secondary {
        action = arcs::current_action(&b.units[attacker]);
    }
    arcs::declare(&mut b.units[attacker], action.clone());
    let desc = arcs::describe(&b.units[attacker], &action);
    if !desc.is_empty() && !shots.is_empty() {
        // a distant artillery shot keeps its target hex secret until it lands (Core p.182)
        let shown = if shots.iter().any(|(_, r, _)| r.plan.kind == "distant") { "the secret hex".to_string() } else { format!("hex {}", label) };
        b.log(format!("  [Ranged] {} {} ({} is in its {} {} arc after that).", a_name, desc, shown, if b.units[attacker].vehicle().is_some() { "turret's" } else { "torso's" }, arcs::arc_name(key.torso_arc)));
    }
    let weapons: Vec<ItemId> = shots.iter().map(|s| s.0).collect();
    let mut weapon_heat: i64 = 0;
    for (w, r, _) in &shots {
        weapon_heat += fire_modes::heat(b, attacker, *w, &r.plan);
    }
    let surcharge = if weapons.is_empty() { 0 } else { crate::heat::weapon_fire_surcharge(&b.units[attacker]) };
    {
        let u = &b.units[attacker];
        let names: Vec<String> = weapons.iter().map(|w| u.items[*w].name.clone()).collect();
        let firing = if names.is_empty() { "nothing".to_string() } else { crate::damage_resolution::py_str_list(&names) };
        let mut line = format!(
            "  [Ranged] {} -> hex {}: range {}, base TN {} ({}",
            a_name, label, ctx.distance, ctx.pre_tn, crate::tn_parts::text(&ctx.parts)
        );
        line += &format!("; a hex is an immobile target {} on each weapon but artillery and Apollo saturation, pp.64, 182, 197); firing {}", ar::IMMOBILE_TMM, firing);
        if u.tracks_heat() {
            line += &format!(" (weapon heat {}", weapon_heat);
            if surcharge != 0 {
                line += &format!(" +{} damaged radical", surcharge);
            }
            line += ")";
        }
        b.log(line);
    }
    report.weapon_heat += weapon_heat + surcharge;
    report.fired.extend(&weapons);
    crate::split_fire::record_aim(b, attacker, Aim::Hex(label.clone()), &weapons, weapon_heat + surcharge);
    // the close homing rounds of this plan arrive now: a person assigns them one by one (the owner, 2026-12-06)
    let homing_of = shots.iter().filter(|(_, r, _)| wp::is_homing_round(&r.munition) && r.plan.kind != "distant").count();
    let mut homing_n = 0;
    for (w, r, tn) in shots {
        if wp::is_homing_round(&r.munition) && r.plan.kind != "distant" {
            homing_n += 1;
        }
        shot(b, ctx, w, &r, tn, (homing_n, homing_of), &mut *pick);
    }
    weapons
}

/// One weapon's shot at the hex.
fn shot(b: &mut Battle, ctx: &HexCtx, w: ItemId, r: &HexRound, tn: i64, homing: (usize, usize), pick: crate::artillery::HomingPick) {
    let attacker = ctx.attacker;
    let label = ctx.hex.clone();
    let wname = b.units[attacker].items[w].name.clone();
    let needs_ammo = b.units[attacker].items[w].needs_ammo.unwrap_or(false) || b.units[attacker].items[w].one_shot.unwrap_or(false);
    let note = if needs_ammo { crate::ammo::take(b, attacker, w, Some(if r.munition.starts_with("net:") { "standard" } else { r.munition.as_str() }), if r.kind.is_empty() { None } else { Some(r.kind.as_str()) }).0 } else { String::new() };
    let round = if r.munition == "standard" { String::new() } else { format!(" ({} round)", r.munition) };
    if r.plan.kind == "distant" {
        // p.182: announced now (ammunition and heat spent this turn), rolled and landed next turn
        let dmg = wp::arrow_damage(b, attacker, w);
        let splash = wp::splash(b, attacker, w);
        crate::artillery::announce_at(b, attacker, w, ctx.t_hex, tn, dmg, splash, &r.munition);
        return;
    }
    if wp::is_homing_round(&r.munition) {
        // a close homing round arrives at once; no roll to hit the hex and no scatter: the payload looks for the TAG-designated target (p.190)
        b.log(format!("    {}{} at hex {}{}: the round arrives (p.190).", wname, round, label, if note.is_empty() { String::new() } else { format!(" [{}]", note) }));
        crate::artillery::homing_payload(b, attacker, w, ctx.t_hex, ctx.a_hex, homing.0, homing.1, pick);
        return;
    }
    let roll = b.roll_2d6();
    // a ranged attack on a BUILDING from an adjacent hex always hits (Core p.56)
    let auto = ctx.building.is_some() && ctx.distance <= 1;
    let hit = auto || roll >= tn;
    let tn_parts = item_parts(b, ctx, w, r, tn);
    let tn_text = crate::tn_parts::text(&tn_parts);
    b.decl_math.push((attacker, crate::battle::DeclTarget::Hex(label.clone()), wname.clone(), tn, tn_parts));
    b.log(format!(
        "    {}{} at hex {}{}: needs {} ({}), rolled {} - {}.",
        wname,
        round,
        label,
        if note.is_empty() { String::new() } else { format!(" [{}]", note) },
        tn,
        tn_text,
        roll,
        if auto { "HIT (a building next to the firer is always hit, p.56)" } else if hit { "HIT" } else { "miss" }
    ));
    if r.munition.starts_with("net:") {
        crate::c3rs::launch(b, attacker, &r.munition, &label, roll, hit);
        return;
    }
    if hit {
        crate::c3rs::struck(b, attacker, w, &label, roll - tn);
    }
    if r.plan.kind == "saturation" {
        // Apollo saturation never scatters (a scatter is in a weapon's own listing, p.181; Apollo's has none): a miss does nothing
        if hit {
            saturation_hit(b, ctx, w, &r.plan);
        }
        return;
    }
    // NARC / iNARC PODS AT A HEX: a Nemesis pod that hits lies in the hex and draws enemy fire from the next phase (the owner, 2026-12-12: "weapons can fire
    // at any target. And in the case of Inarc, Nemesis pods that are fired at a hex still attract fire", a forum ruling: electronics.rs `HexPod`);
    // Any pod can technically sit in a hex (the owner, 2026-12-12), but only a Nemesis pod does anything there yet: Narc and ECM pods in a hex belong to
    // rules not added yet ("Narc and ECM would be edge cases for a set of rules we haven't added yet"), so those land with no effect
    if crate::electronics::is_narc(b, attacker, w) {
        if !hit {
            return;
        }
        if r.munition == "nemesis" {
            crate::electronics::place_hex_pod(b, attacker, &label);
            b.log(format!("      The Nemesis pod lies in hex {}: from the next phase it draws enemy Narc, Artemis IV and semi-guided missiles on a line through it, and Arrow IV homing rounds aimed next to it (p.194).", label));
        } else {
            b.log("      The pod lies in the hex with no effect: only a Nemesis pod does anything in a hex.".to_string());
        }
        return;
    }
    let arrow = wp::is_arrow(b, attacker, w);
    let cannon = wp::is_art_cannon(b, attacker, w);
    let scatters = arrow || cannon || r.plan.thunder_missile();
    let land = if hit {
        Some(ctx.t_hex)
    } else if scatters {
        scatter(b, ctx, w, tn - roll)
    } else {
        None // an ordinary miss at the ground goes nowhere that matters
    };
    let Some(at) = land else { return };
    let at_label = hex_geometry::hex_label(at.0, at.1).unwrap_or_default();
    if arrow || cannon {
        if fire_modes::is_hex_effect(&r.plan) {
            crate::hex_munitions::land(b, attacker, w, &r.munition, at);
        } else {
            let dmg = if arrow { wp::arrow_damage(b, attacker, w) } else { fire_modes::damage_per(b, attacker, w, &r.plan).unwrap_or(0) };
            let splash = wp::splash(b, attacker, w);
            b.log(format!("      the shell bursts on {}: {} area-effect damage there, {} next to it (pp.182-183).", at_label, dmg, splash));
            if let Ok(t) = hex_geometry::parse_hex_label(&ctx.hex) {
                b.blast_aim(t);
            }
            crate::artillery::wide_blast(b, attacker, w);
            crate::artillery::area_strike(b, attacker, ctx.a_hex, at, dmg, splash, None);
        }
        return;
    }
    if r.plan.thunder_missile() {
        crate::hex_munitions::land(b, attacker, w, &r.munition, at);
        return;
    }
    if r.munition == "airburst" {
        crate::hex_munitions::airburst(b, attacker, w, at);
        return;
    }
    // A MISSILE VOLLEY OF 15+ DAMAGE at a hex with minefields in it clears them (p.156): declared at the hex, on a hit, no Cluster Hits Table roll
    if r.munition == "standard" && b.units[attacker].items[w].damage_type.as_deref() == Some("Missile") && b.minefields.iter().any(|m| m.hex == at_label) {
        let rack = b.units[attacker].items[w].rack_size.unwrap_or(0);
        let per = if b.units[attacker].items[w].name.to_uppercase().contains("SRM") { 2 } else { 1 };
        if rack * per >= 15 {
            b.log(format!("      {} rated damage {}: aimed at clearing the minefields in {} (p.156).", b.units[attacker].items[w].name, rack * per, at_label));
            crate::hex_munitions::clear_by_blast(b, &at_label);
            return;
        }
    }
    // A BUILDING is hit as a target of its own (Core p.56): a cluster weapon that hits rolls its BEST Cluster Hits result (p.136), so every missile
    // counts. The damage is worked out and logged; it is not applied to the building's Construction Factor yet (passive terrain, backlog C2).
    if let Some(cf) = ctx.building {
        if !fire_modes::is_inferno(&r.plan) {
            let per = fire_modes::damage_per(b, attacker, w, &r.plan).unwrap_or(0);
            let missiles = fire_modes::column(b, attacker, w, &r.plan).unwrap_or(1);
            if b.board.interiors {
                let damage = crate::infantry_fire::on_a_building(b, attacker, w).unwrap_or(per * missiles);
                crate::buildings::strike(b, attacker, &label, damage);
            } else {
            b.log(format!("      The building in {} (Construction Factor {}) is struck: {} damage{} (not applied yet: buildings are passive terrain).", label, cf, per * missiles, if missiles > 1 { " (best cluster result, p.136)" } else { "" }));
            }
        }
    }
    // (heat on a civilian building brings it down instead, p.135)
    if crate::buildings::at(&b.board, &label).is_some_and(|x| x.class == crate::buildings::Class::Civilian) && (fire_modes::is_inferno(&r.plan) || r.munition == "incendiary" || wp::heat_causing(b, attacker, w)) {
        if fire_modes::is_inferno(&r.plan) {
            crate::buildings::strike(b, attacker, &label, 1);
        }
        return;
    }
    // FIRE (p.123): inferno missiles by the missile, heat-causing weapons by the heat they would put on a BattleMech
    if fire_modes::is_inferno(&r.plan) || r.munition == "incendiary" {   // incendiary missiles count as inferno ones toward a fire (stand-in: TO:AR Starting Fires table, on hold)
        let rack = b.units[attacker].items[w].rack_size.unwrap_or(1);
        let croll = b.roll_2d6();
        let n = crate::damage_resolution::cluster_hits_count(b, rack, croll).unwrap_or(rack);
        b.log(format!("      {} inferno missile{} strike the hex (cluster roll {}): toward setting it alight (p.123).", n, if n == 1 { "" } else { "s" }, croll));
        add_fire(b, &label, 0, n);
        return;
    }
    if wp::heat_causing(b, attacker, w) {
        let mut d6 = |b: &mut Battle, n: i64| (0..n).map(|_| b.pick_number(6)).sum::<i64>();
        let heat = wp::target_heat(b, attacker, w, &mut d6);
        b.log(format!("      {} heat into the hex: toward setting it alight (p.123).", heat));
        add_fire(b, &label, heat, 0);
        return;
    }
    // The owner, 2026-12-03: "If say a laser is shot it will do nothing ... we say that the ground does not care."
    if ctx.building.is_none() {
        b.log("      No effect: the ground does not care.".to_string());
    }
}

/// An Apollo saturation salvo that hit the hex (Core p.197): the cluster roll as usual (no MRM -1), each AMS of any unit in the hex engages
/// the whole salvo (all units there count as targeted), a third of the missiles that connect (rounded normally) is area-effect damage to
/// EVERY unit in the hex, friend or foe. Each AMS that engages costs its heat (`Battle::ams_heat_owed`). NOT BUILT: the building and the people
/// in it (the engine's buildings are passive terrain; a rules question for later, the owner 2026-12-10).
fn saturation_hit(b: &mut Battle, ctx: &HexCtx, w: ItemId, plan: &ShotPlan) {
    let attacker = ctx.attacker;
    let wname = b.units[attacker].items[w].name.clone();
    let here: Vec<UnitId> = (0..b.units.len())
        .filter(|&u| !b.is_destroyed(u) && b.units[u].hex.as_deref().and_then(|h| hex_geometry::parse_hex_label(h).ok()) == Some(if crate::buildings::at(&b.board, &ctx.hex).is_some() { hex_geometry::inside(ctx.t_hex) } else { ctx.t_hex }))
        .collect();
    let Some(col) = fire_modes::column(b, attacker, w, plan) else { return };
    // every AMS covering the attacker, on any unit in the hex, engages once (a laser AMS or an ammunition one with a shot left, 2 a turn)
    let mut engaged = 0;
    let mut names: Vec<String> = Vec::new();
    for &u in &here {
        if !crate::ams::can_engage(&b.units[u]) {
            continue;
        }
        let used = |b: &Battle, i: ItemId| -> i64 {
            match &b.units[u].ams_used {
                Some(serde_json::Value::Object(o)) => o.get(&i.to_string()).and_then(|v| v.as_i64()).unwrap_or(0),
                _ => 0,
            }
        };
        for i in crate::ams::covering(b, u, ctx.a_hex, None) {
            if used(b, i) >= crate::ams::ENGAGEMENTS_PER_TURN || crate::ams::shots_left(&b.units[u], i) < 1.0 {
                continue;
            }
            if let Some(serde_json::Value::Object(o)) = &mut b.units[u].ams_used {
                let n = o.get(&i.to_string()).and_then(|v| v.as_i64()).unwrap_or(0) + 1;
                o.insert(i.to_string(), serde_json::json!(n));
            }
            crate::ammo::spend(b, u, i, None, None);
            // an AMS that fires makes its heat (p.206), added to its unit's turn (the owner, 2026-12-10: "if AMS activates it costs heat")
            b.ams_heat_owed.push((u, b.units[u].items[i].heat.unwrap_or(0)));
            engaged += 1;
            names.push(format!("{}'s {}", b.units[u].side_name.clone().unwrap_or_default(), b.units[u].items[i].name));
        }
    }
    let modi = fire_modes::cluster_modifier(b, attacker, w, plan) + crate::ams::CLUSTER_MODIFIER * engaged;
    let raw = b.roll_2d6();
    if raw + modi >= 2 {
        b.ev("BLAST").unit(attacker).sub("ripple").what(&ctx.hex).n(0).emit(b); // the explosion graphic: a ripple of small bursts, when any missile survives the AMS
    }
    if raw + modi < 2 {
        b.log(format!("      {} saturation: cluster roll {} {:+} (AMS {}) = {} - below 2, every missile destroyed.", wname, raw, modi, names.join(" + "), raw + modi));
        return;
    }
    let hits = crate::damage_resolution::cluster_hits_count(b, col, 12.min(2.max(raw + modi))).unwrap_or(0);
    let total = fire_modes::third(hits);
    b.log(format!(
        "      {} saturation: cluster roll {} {:+}{} on the {}-column table -> {} connect; / 3 = {} area-effect damage to everything in hex {} (p.197).",
        wname,
        raw,
        modi,
        if engaged > 0 { format!(" (AMS {})", names.join(" + ")) } else { String::new() },
        col,
        hits,
        total,
        ctx.hex
    ));
    if total <= 0 {
        return;
    }
    // CORE_BUILDINGS: the salvo hits the building and everyone inside it, nobody on the roof (Core p.197)
    crate::buildings::strike(b, attacker, &ctx.hex, total);
    let base = crate::artillery::burst_level(&b.board, ctx.t_hex, false);
    for u in here {
        if crate::artillery::blast_hits(b, ctx.t_hex, base, u).is_none() {
            continue; // (too high in the air, or wholly under water: Core p.181)
        }
        let name = b.units[u].side_name.clone().unwrap_or_default();
        let facing = hex_geometry::compass_to_facing(&b.units[u].facing).unwrap();
        let side = ar::attack_side_on(b, u, ctx.a_hex, ctx.t_hex, facing, ar::standing(), ar::standing());
        b.log(format!("      {} is in the hex: {} area-effect damage.", name, total));
        ar::resolve_area(b, u, total, side, ar::Cover::No);
    }
}

/// A missed artillery shell or thunder salvo scatters (pp.182, 193): half the Margin of Failure, rounded up, on the Scatter Diagram, held
/// inside the firing arc. Returns where it lands, or None off the board.
fn scatter(b: &mut Battle, ctx: &HexCtx, w: ItemId, mof: i64) -> Option<(i64, i64)> {
    let steps_wanted = -((-mof).div_euclid(2));
    let direction = b.pick_number(6) - 1;
    let arc = crate::artillery::arc_steps(b, ctx.attacker, w, ctx.t_hex);
    let steps = steps_wanted.min(arc[direction as usize]);
    let (dx, dy) = hex_geometry::FACING_DELTAS[direction as usize];
    let land = (ctx.t_hex.0 + dx * steps, ctx.t_hex.1 + dy * steps);
    let l = hex_geometry::hex_label(land.0, land.1).ok();
    let on_board = l.as_ref().is_some_and(|l| b.board.hexes.contains_key(l));
    b.log(format!(
        "      Missed by {}: scatters {} hex{} (direction {}){} to {}{}.",
        mof,
        steps,
        if steps == 1 { "" } else { "es" },
        direction + 1,
        if steps < steps_wanted { ", held by the firing arc" } else { "" },
        l.unwrap_or_else(|| "off the board".into()),
        if on_board { "" } else { " - no effect" }
    ));
    if on_board { Some(land) } else { None }
}

fn add_fire(b: &mut Battle, hex: &str, heat: i64, infernos: i64) {
    if let Some(e) = b.hex_ignition.iter_mut().find(|e| e.0 == hex) {
        e.1 += heat;
        e.2 += infernos;
    } else {
        b.hex_ignition.push((hex.to_string(), heat, infernos));
    }
}

/// The Construction Factor of the building in `hex` (the board's `bldg_cf`, 90 when the file gives none), None when there is no building.
pub fn building_cf(b: &Battle, hex: &str) -> Option<i64> {
    let f = &b.board.hexes.get(hex)?.features;
    if !f.has("building") {
        return None;
    }
    Some(f.get("bldg_cf").and_then(|v| v.first()).and_then(|s| s.trim().parse::<i64>().ok()).unwrap_or(90))
}

/// The heat a hex needs in one phase to catch fire, or why it cannot burn (p.123; a building hex, p.136).
pub fn ignition_need(b: &Battle, hex: &str) -> Result<i64, &'static str> {
    let Some(info) = b.board.hexes.get(hex) else { return Err("off the board") };
    let f = &info.features;
    let num = |name: &str| f.get(name).and_then(|v| v.first()).and_then(|s| s.trim().parse::<i64>().ok());
    if let Some(bl) = info.bld {
        // CORE_BUILDINGS: by its Core class, once for each of its levels (p.136); a civilian building does not burn, the attack destroys it (p.135)
        return if bl.class == crate::buildings::Class::Civilian { Err("a civilian building falls to the attack instead of burning") } else { Ok(bl.class.rank() * bl.levels) };
    }
    if f.has("building") {
        // Fire Heat per Building Level: 1 a class (Light 1, Medium 2, Heavy 3, Hardened 4), once for each of its levels (p.136)
        let class = num("building").unwrap_or(1).clamp(1, 4);
        let levels = num("bldg_elev").unwrap_or(1).max(1);
        return Ok(class * levels);
    }
    if !(f.has("woods") || f.has("jungle") || f.has("foliage_elev")) {
        return Err("only woods, jungle, foliage and buildings burn");
    }
    if ["ice", "mud", "snow", "swamp"].iter().any(|k| f.has(k)) {
        return Err("ice, mud, snow or swamp keep it from burning");
    }
    Ok(FIRE_THRESHOLD)
}

/// A hex catches fire (or starts the battle burning): it burns for the rest of the game and counts as light smoke (Core pp.123-124).
pub fn set_fire(b: &mut Battle, label: &str) -> bool {
    if !b.fires.insert(label.to_string()) {
        return false;
    }
    if b.board.hexes.get(label).is_some_and(|h| h.smoke.is_none()) {
        b.board.hexes.get_mut(label).unwrap().smoke = Some(crate::board_parser::Smoke { density: crate::smoke::LIGHT.to_string(), until: i64::MAX / 2, thin_at: 0 });
        b.board_changed();
        b.smoky.insert(label.to_string());
    }
    true
}

/// End of the Ranged Attack Phase (p.123): every hex that took enough heat or inferno missiles this phase catches fire now.
pub fn ignite(b: &mut Battle) {
    let tally = std::mem::take(&mut b.hex_ignition);
    for (hex, heat, infernos) in tally {
        if b.fires.contains(&hex) {
            continue;
        }
        match ignition_need(b, &hex) {
            Ok(need) if heat >= need || infernos >= FIRE_THRESHOLD => {
                b.log(format!("  [Fire] Hex {} catches fire ({} heat, {} inferno missile{} this phase; it needed {} heat or {} missiles; p.123).", hex, heat, infernos, if infernos == 1 { "" } else { "s" }, need, FIRE_THRESHOLD));
                set_fire(b, &hex);
            }
            Ok(need) => b.log(format!("  [Fire] Hex {} does not catch fire: {} heat and {} inferno missile{} this phase, it needs {} heat or {} missiles (p.123).", hex, heat, infernos, if infernos == 1 { "" } else { "s" }, need, FIRE_THRESHOLD)),
            Err(why) => b.log(format!("  [Fire] Hex {} cannot be set alight: {} (p.123).", hex, why)),
        }
    }
}
