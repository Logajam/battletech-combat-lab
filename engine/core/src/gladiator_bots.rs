// INTEGRATION__bots.py for Gladiator duels: the bots' choices computed by the Rust bots instead of read back from
// decisions.json. Several enemies (Legate, kill-curve targeting), Princess and the other research layers are not
// translated yet: asking for one of them is a loud panic naming what is missing, never a quiet default.
use crate::attack_resolution::{DeclChoice, DeclCtx};
use crate::battle::{Battle, UnitId};
use crate::fire_modes::Planner;
use crate::mech_state::ArcAction;
use crate::move_select::{self, Ties};
use crate::orchestrator::{BotSet, PathGate};
use crate::physical::PhysOption;
use crate::ranged_combat::Pick;

#[derive(Default)]
pub struct GladiatorBots;

impl BotSet for GladiatorBots {
    #[allow(unused)]
    fn choose_foe(&mut self, b: &mut Battle, mover: UnitId) -> Option<UnitId> {
        // this unit's team settings while it decides (team_settings.rs)
        crate::team_settings::with_unit(b, mover, |b| {
            if b.units[mover].bot == "gladiator" {
                if let Some(f) = crate::legate::foe_for(b, mover) {
                    return Some(f);
                }
            }
            // forces.choose_foe(...) or forces.any_enemy(...): the foe a unit still plans against when its last enemy fell earlier in
            // the same phase (destroyed or not)
            crate::forces::choose_foe(b, mover).or_else(|| (0..b.units.len()).find(|u| b.units[*u].team != b.units[mover].team))
        })
    }

    #[allow(unused)]
    fn choose_target(&mut self, b: &mut Battle, attacker: UnitId) -> Option<UnitId> {
        // this unit's team settings while it decides (team_settings.rs)
        crate::team_settings::with_unit(b, attacker, |b| {
            if b.units[attacker].is_princess_family() {
                return crate::bot_targets::princess_choose_target(b, attacker);
            }
            if b.units[attacker].bot == "hydra" {
                return crate::hydra::choose_target(b, attacker);
            }
            if b.units[attacker].bot == "bttt" {
                return crate::bttt::choose_target(b, attacker);
            }
            if crate::duke::is_duke(b, attacker) {
                return crate::duke::choose_target(b, attacker);
            }
            crate::bot_targets::gladiator_choose_target(b, attacker)
        })
    }

    fn fire_pick_active(&mut self, b: &mut Battle) -> bool {
        crate::bot_targets::fire_pick_active(b)
    }

    fn fire_pick(&mut self, b: &mut Battle, candidates: &[UnitId]) -> UnitId {
        // Duke declares in roster order (MakaMek's WeaponsEngine takes the first unit that has not declared)
        if !candidates.is_empty() && candidates.iter().all(|u| crate::duke::is_duke(b, *u)) {
            return candidates[0];
        }
        crate::bot_targets::fire_pick(b, candidates)
    }

    fn move_pick(&mut self, b: &mut Battle, candidates: &[UnitId]) -> Option<UnitId> {
        // BTTT picks the unit to move at random (a hash of the turn and the candidates: bttt.rs)
        if let Some(u) = crate::bttt::move_pick(b, candidates) {
            return Some(u);
        }
        // Duke's move order, MakaMek's roles (duke.rs), when every unit to choose from is Duke's
        if let Some(u) = crate::duke::move_pick(b, candidates) {
            return Some(u);
        }
        crate::hydra::picks_move_order(b, candidates).then(|| crate::hydra::move_pick(b, candidates))
    }

    fn choose_aim(&mut self, b: &mut Battle, attacker: UnitId) -> Option<crate::split_fire::Aim> {
        use crate::split_fire::Aim;
        let target = self.choose_target(b, attacker);
        // Hydra with a launcher and no shot at its target shells a hex instead (hydra.rs `shell_hex`); every other bot aims at its unit target
        if b.units[attacker].bot == "hydra" {
            let shells = crate::team_settings::with_unit(b, attacker, |b| crate::hydra::shell_hex(b, attacker));
            if let Some((hex, _)) = shells {
                let no_shot = target.is_none_or(|t| crate::bot_targets::dry_declare_as(b, attacker, t, false).is_none_or(|(_, dmg, _)| dmg <= 0.0));
                if no_shot {
                    return Some(Aim::Hex(hex));
                }
            }
        }
        target.map(Aim::Unit)
    }

    fn next_secondary_aim(&mut self, b: &mut Battle, attacker: UnitId, _primary: &crate::split_fire::Aim, done: &[crate::split_fire::Aim]) -> Option<Option<crate::split_fire::Aim>> {
        use crate::split_fire::Aim;
        if b.units[attacker].bot != "hydra" {
            return None;
        }
        if done.iter().any(|a| matches!(a, Aim::Hex(_))) {
            return Some(None);
        }
        // Hydra's launchers go off beside its other weapons, at the hex worth most (None: no such shot, the usual split-fire rule)
        crate::team_settings::with_unit(b, attacker, |b| crate::hydra::shell_hex(b, attacker)).map(|(hex, _)| Some(Aim::Hex(hex)))
    }

    fn raise_shield(&mut self, b: &mut Battle, u: UnitId, arms: &[String], phase: &str) -> Option<Option<String>> {
        // Hydra weighs its shield (hydra_gear.rs); every other bot follows STUB_RAISE_SHIELD
        if b.units[u].bot != "hydra" {
            return None;
        }
        Some(crate::team_settings::with_unit(b, u, |b| crate::hydra_gear::raises(b, u, arms, phase)))
    }

    fn hex_declaration(&mut self, b: &mut Battle, ctx: &crate::hex_attack::HexCtx) -> crate::hex_attack::HexChoice {
        let shells = crate::team_settings::with_unit(b, ctx.attacker, |b| crate::hydra::shell_hex(b, ctx.attacker));
        crate::hex_attack::HexChoice { weapons: shells.filter(|(h, _)| *h == ctx.hex).map_or(Vec::new(), |(_, w)| w), twist: None }
    }

    #[allow(unused)]
    fn choose_declaration(&mut self, b: &mut Battle, ctx: &DeclCtx, planner: &mut Planner, attacker: UnitId, target: UnitId) -> DeclChoice {
        // this unit's team settings while it decides (team_settings.rs)
        crate::team_settings::with_unit(b, attacker, |b| {
            if b.units[attacker].is_princess_family() {
                return crate::gladiator::choose_declaration_princess(b, ctx, planner, attacker, target);
            }
            if b.units[attacker].bot == "bttt" {
                return crate::bttt::choose_declaration(b, ctx, attacker, target);
            }
            if crate::duke::is_duke(b, attacker) {
                return crate::duke::choose_declaration(b, ctx, attacker, target);
            }
            crate::gladiator::choose_declaration(b, ctx, planner, attacker, target)
        })
    }

    #[allow(unused)]
    fn choose_physical(&mut self, b: &mut Battle, attacker: UnitId, target: UnitId) -> Option<(i64, Vec<PhysOption>, ArcAction)> {
        // this unit's team settings while it decides (team_settings.rs)
        crate::team_settings::with_unit(b, attacker, |b| {
            if b.units[attacker].is_princess_family() {
                return crate::princess_fire::choose_physical(b, attacker, target);
            }
            if crate::duke::is_duke(b, attacker) {
                return None; // Duke (MakaMek's bot) declares no physical attacks yet (duke.rs)
            }
            crate::physical::choose_attack(b, attacker, target)
        })
    }

    #[allow(unused)]
    fn choose_movement(&mut self, b: &mut Battle, mover: UnitId, other: UnitId, moves_first: bool, standup_mp: Option<i64>, entry_edge: Option<&[String]>) -> (Option<Pick>, String, PathGate) {
        // this unit's team settings while it decides (team_settings.rs)
        crate::team_settings::with_unit(b, mover, |b| {
            let mut ties = Ties { recorded: None, missed: false };
            let close = if b.units[mover].infantry().is_some() { crate::infantry_fire::stands_to_fire(b, mover).or_else(|| crate::anti_mech::approach(b, mover, standup_mp, entry_edge)) } else { None };
            let (pick, note) = if let Some((p, why)) = close {
                (Some(p), why)
            } else if b.units[mover].bot == "hydra" {
                crate::hydra::choose_movement(b, mover, other, moves_first, standup_mp, entry_edge)
            } else if crate::duke::is_duke(b, mover) {
                crate::duke::choose_movement(b, mover, other, moves_first, standup_mp, entry_edge, &mut ties)
            } else if let Some(r) = (b.units[mover].bot == "bttt").then(|| crate::bttt::choose_movement(b, mover, standup_mp, entry_edge)).flatten() {
                // BTTT's own walk (bttt.rs); a move it does not make itself (entering the map) falls to Gladiator's below
                r
            } else if b.units[mover].is_princess_family() {
                // CASPAR = Princess's whole movement ranker with the Mutual Support doctrine swapped in (caspar.rs)
                crate::princess_modern::choose_as(b, mover, other, moves_first, standup_mp, entry_edge, &mut ties, b.units[mover].bot == "caspar")
            } else {
                move_select::choose(b, mover, other, moves_first, standup_mp, entry_edge, &mut ties)
            };
            let gate = match &pick {
                Some(p) => match crate::drawn_route::route_gate(b, mover, p) {
                    // a pick that carries its route (BTTT's walk): that route's own PSRs and hazard
                    Some((psrs, hazard)) => PathGate { psrs: Some(psrs), hazard: Some(hazard) },
                    None => {
                        let (psrs, hazard) = crate::ranged_combat::path_notes(b, mover, p, standup_mp, entry_edge);
                        PathGate { psrs, hazard }
                    }
                },
                None => PathGate::default(),
            };
            (pick, note, gate)
        })
    }

    fn unit_moved(&mut self, b: &mut Battle, mover: UnitId, start_hex: Option<&str>) {
        crate::princess_memory::unit_moved(b, mover, start_hex);
    }

    fn end_of_turn(&mut self, b: &mut Battle) {
        crate::princess_memory::end_of_turn(b);
    }

    #[allow(unused)]
    fn start_movement(&mut self, b: &mut Battle) {
        b.hydra.start_movement_phase();
        crate::legate::plan_turn(b);
        // T16: Princess-family units start to be managed before the first Heat Phase
        crate::bot_heat_equipment::begin_battle(b);
    }

    fn manage_heat_equipment(&mut self, b: &mut Battle) {
        crate::bot_heat_equipment::manage_owned_units(b);
        // Hydra's stealth systems, weighed for the turn to come (hydra_gear.rs); a person's unit goes by the person's switches
        for u in 0..b.units.len() {
            let person = b.units[u].side_name.clone().is_some_and(|n| b.player.is_player(&n));
            if b.units[u].bot == "hydra" && !person && !b.is_destroyed(u) {
                crate::team_settings::with_unit(b, u, |b| crate::hydra_gear::review_stealth(b, u));
            }
        }
    }

    fn choose_tag(&mut self, b: &mut Battle, attacker: UnitId, cands: &[crate::tag::TagCandidate]) -> Option<Option<(UnitId, &'static str)>> {
        // nothing a unit could TAG (the engine offers a bare hex too, for a person): the stubs decide as before
        if cands.is_empty() {
            return None;
        }
        // BTTT has a TAG phase of its own: TAG weapons only, the best enemy by its value (bttt.rs); every other bot: the engine's stub
        if b.units[attacker].bot == "bttt" {
            return crate::bttt::choose_tag(b, attacker, cands);
        }
        None
    }

    fn choose_spot(&mut self, b: &mut Battle, u: UnitId) -> Option<(UnitId, bool)> {
        // this unit's team settings while it decides (team_settings.rs)
        crate::team_settings::with_unit(b, u, |b| {
            if b.units[u].bot == "hydra" {
                return crate::hydra::choose_spot(b, u); // Hydra prices a spot (hydra.rs, 2026-11-21)
            }
            if b.units[u].bot == "bttt" {
                return crate::bttt::choose_spot(b, u); // BTTT spots when it has nothing to shoot (bttt.rs)
            }
            if crate::duke::is_duke(b, u) {
                return None; // Duke (MakaMek's bot) spots for no one (duke.rs)
            }
            if !b.units[u].is_princess_family() {
                return crate::stubs::stub_spot(b, u); // Gladiator: the stub (the owner: stub markers for what it can't do yet)
            }
            // Princess / CASPAR price their own firing plan first (MegaMek FireControl.getSpotAction takes the plan): her
            // target and her weapon choice, worked out dry (no stub warning, no log line) as the bridge does
            let plan = match self.choose_target(b, u) {
                None => None,
                Some(target) => {
                    b.log.quiet += 1;
                    let damage = match crate::attack_resolution::prepare_declaration(b, u, target, true) {
                        crate::attack_resolution::Prep::Ready(ctx) => {
                            let mut planner = crate::fire_modes::Planner::new(u, target, &ctx.adjust, ctx.ams_share, ctx.pod_values.clone(), Some(ctx.hex_offset));
                            let choice = self.choose_declaration(b, &ctx, &mut planner, u, target);
                            if choice.weapons.is_empty() { None } else { Some(choice.exp_dmg) }
                        }
                        _ => None,
                    };
                    b.log.quiet -= 1;
                    damage
                }
            };
            crate::spotting::princess_spot(b, u, plan)
        })
    }

    fn end_movement(&mut self, b: &mut Battle) {
        crate::legate::end_phase(b);
    }

    fn records_declared_damage(&self, b: &Battle, attacker: UnitId) -> bool {
        // bots.records_declared_damage: Princess always; a Gladiator when it borrows Princess's target choice or runs the
        // kill-curve director
        b.units[attacker].is_princess_family() || matches!(b.cfg.s("STUB_GLADIATOR_TARGET"), "princess_plan" | "kill_curve")
    }

    fn reset_assigned(&mut self, b: &mut Battle) {
        crate::princess_fire::reset_assigned(b);
        b.hydra.start_fire_phase();
    }

    fn assign_damage(&mut self, b: &mut Battle, attacker: UnitId, target: UnitId, dmg: f64) {
        let team = b.units[attacker].team.clone().unwrap_or_default();
        crate::princess_fire::assign_damage(b, &team, target, dmg);
    }
}
