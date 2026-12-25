//! HUMAN CONTROLLER (BattleROM, first playable slice, step E1; INTEGRATION__PLAYER_DECISIONS.md Section 15). Not translated
//! from the Python.
//!
//! `HumanBots` is a `BotSet` that hands the decisions of the units a person controls to a `Controller` and lets every other
//! unit's decisions go to the normal bots (`GladiatorBots`, which routes to Princess / Hydra / CASPAR by the unit's own bot).
//! The engine has no clock: a controller call simply does not return until it has an answer, so a person (a channel to a
//! web page, a script) can take as long as it likes. Every answer a controller gives is written to `log`, the decision
//! list: replaying a game, going back to a point and changing one answer, or taking over a bot's unit mid-replay is
//! feeding that list back in.
//!
//! Nothing here changes a battle whose controller passes every question on to the normal bot
//! (`tests/human_bots.rs`: same log as a plain run).
use std::collections::HashSet;

use crate::attack_resolution::{DeclChoice, DeclCtx};
use crate::split_fire::Aim;
use crate::battle::{Battle, UnitId};
use crate::fire_modes::Planner;
use crate::gladiator_bots::GladiatorBots;
use crate::mech_state::ArcAction;
use crate::orchestrator::{BotSet, PathGate};
use crate::physical::PhysOption;
use crate::ranged_combat::Pick;

/// A physical attack answer: (worth, the attacks, the torso action) as `BotSet::choose_physical` gives it.
pub type PhysicalChoice = Option<(i64, Vec<PhysOption>, ArcAction)>;

/// One answer a controller gave: the unit it was about and what it chose.
#[derive(Clone, Debug)]
pub enum Decision {
    /// which unit of a side moves next
    MoveOrder { chosen: UnitId },
    /// which of a side's units declares fire next (Core p.56: the player picks)
    FireOrder { chosen: UnitId },
    /// a unit's finished move (None: stays where it is)
    Movement { unit: UnitId, pick: Option<Pick> },
    /// the one enemy a unit fires at (None: holds fire)
    Target { unit: UnitId, target: Option<UnitId> },
    /// the weapons, torso twist / arm flip and the physical attack planned beside them
    Declaration { unit: UnitId, target: UnitId, choice: DeclChoice },
    /// the physical attack after the ranged phase
    Physical { unit: UnitId, target: UnitId, choice: PhysicalChoice },
    /// any other answer (stand up, MASC, End Phase switches, TAG, spot): what it was about and the answer as text
    Choice { unit: UnitId, kind: &'static str, answer: String },
}

/// What answers for a person's units. Each method is called only for a unit the person controls and may take any time.
/// `inner` is the normal bot for the same question, for a controller that wants its advice or to pass a question on.
pub trait Controller {
    fn move_order(&mut self, b: &mut Battle, candidates: &[UnitId], inner: &mut GladiatorBots) -> UnitId;
    #[allow(clippy::too_many_arguments)]
    fn movement(&mut self, b: &mut Battle, mover: UnitId, other: UnitId, moves_first: bool, standup_mp: Option<i64>, entry_edge: Option<&[String]>, inner: &mut GladiatorBots) -> (Option<Pick>, String, PathGate);
    fn target(&mut self, b: &mut Battle, attacker: UnitId, inner: &mut GladiatorBots) -> Option<UnitId>;
    /// Which of the person's units declares fire at this selection (Core p.56, Declaration Order: the side whose turn it is picks ANY of its
    /// units that has not declared; nothing is declared until the person commits a plan for it). `candidates` are those units, at least two,
    /// the one whose slot this is first. Default: the first (the order the bots would use).
    fn fire_order(&mut self, _b: &mut Battle, candidates: &[UnitId], _inner: &mut GladiatorBots) -> UnitId {
        candidates[0]
    }
    /// Does this controller decide again after each failed stand and after a fall partway through a move (G3, the owner 2026-11-26)? The
    /// play page does (`Screen`); a controller that says no leaves the engine's own retries, so a pass-through person plays the plain battle.
    fn decides_each_stand(&self) -> bool {
        false
    }
    /// A further (secondary) target after the primary and the ones in `done`; None: no more (the default: a person's unit fires at one target).
    fn secondary(&mut self, _b: &mut Battle, _attacker: UnitId, _primary: UnitId, _done: &[UnitId], _inner: &mut GladiatorBots) -> Option<UnitId> {
        None
    }
    fn declaration(&mut self, b: &mut Battle, ctx: &DeclCtx, planner: &mut Planner, attacker: UnitId, target: UnitId, inner: &mut GladiatorBots) -> DeclChoice;
    fn physical(&mut self, b: &mut Battle, attacker: UnitId, target: UnitId, inner: &mut GladiatorBots) -> PhysicalChoice;
    /// Nobody to hit, but a building beside the unit (`physical::building_options`).
    fn strike_building(&mut self, _b: &mut Battle, _attacker: UnitId) -> Vec<PhysOption> {
        Vec::new()
    }
    /// A unit is about to move: MASC / supercharger and similar switches. Returns what was set, as text (None: nothing asked).
    fn before_move(&mut self, _b: &mut Battle, _mover: UnitId) -> Option<String> {
        None
    }
    /// Does this controller choose MASC / supercharger use together with the destination (the play page does; `Screen`)? A controller that
    /// says no leaves the stub's policy, which never uses them for a person's unit.
    fn decides_boost(&self) -> bool {
        false
    }
    /// The MASC / supercharger rolls this controller made while choosing the move (the systems that failed); cleared by the call.
    fn take_boost_failures(&mut self, _mover: UnitId) -> Vec<&'static str> {
        Vec::new()
    }
    /// Does the MechWarrior eject this Movement Phase (TO:AR p.164)?
    fn eject(&mut self, _b: &mut Battle, _mover: UnitId) -> bool {
        false
    }
    /// After its ground move: does the unit drop to the ground (p.51)?
    fn drop_prone(&mut self, _b: &mut Battle, _mover: UnitId) -> bool {
        false
    }
    /// A unit that stays prone: the facing it turns to (p.51), or None.
    fn prone_turn(&mut self, _b: &mut Battle, _mover: UnitId) -> Option<String> {
        None
    }
    /// May a prone unit that can stand try to?
    fn stand_up(&mut self, _b: &mut Battle, _mover: UnitId) -> bool {
        true
    }
    /// A unit that stands: does it walk this turn (else it runs)? Core pp.44, 51: declared before the first attempt.
    fn stands_walking(&mut self, _b: &mut Battle, _mover: UnitId) -> bool {
        false
    }
    /// A unit that stands: carefully (TO:AR p.22)?
    fn careful_stand(&mut self, _b: &mut Battle, _mover: UnitId) -> bool {
        false
    }
    /// The Heat Phase is about to start for this unit.
    fn end_phase(&mut self, _b: &mut Battle, _u: UnitId, _weapon_heat: i64) -> Option<String> {
        None
    }
    /// The primary target as a unit or a hex (hex_attack.rs). Default: the unit `target`.
    fn target_aim(&mut self, b: &mut Battle, attacker: UnitId, inner: &mut GladiatorBots) -> Option<Aim> {
        self.target(b, attacker, inner).map(Aim::Unit)
    }
    /// A further target, unit or hex, after the primary and the ones in `done`; None: no more. Default: `secondary` for a unit primary.
    fn secondary_aim(&mut self, b: &mut Battle, attacker: UnitId, primary: &Aim, done: &[Aim], inner: &mut GladiatorBots) -> Option<Aim> {
        let Aim::Unit(p) = primary else { return None };
        let units: Vec<UnitId> = done.iter().filter_map(|a| a.unit()).collect();
        self.secondary(b, attacker, *p, &units, inner).map(Aim::Unit)
    }
    /// The weapons fired at a hex the person targets (hex_attack.rs). Default: none.
    fn hex_declaration(&mut self, _b: &mut Battle, _ctx: &crate::hex_attack::HexCtx) -> crate::hex_attack::HexChoice {
        crate::hex_attack::HexChoice::default()
    }
    /// A person assigns one homing round to one of the TAG-designated targets in reach (index into `cands`). Default: the nearest.
    /// A person's shield question (p.195): the arm to raise, or None to keep it lowered. Default: lowered.
    fn raise_shield(&mut self, _b: &mut Battle, _u: UnitId, _arms: &[String], _phase: &str) -> Option<String> {
        None
    }
    /// One thing out of a list (`play_session`'s "choice" question): `what` it is about ("assault", "sweep", "jam"), the phase, the words, the options. The index.
    fn choice(&mut self, _b: &mut Battle, _u: UnitId, _what: &'static str, _phase: &str, _text: &str, _options: &[String]) -> usize {
        0
    }
    fn homing_target(&mut self, _b: &mut Battle, _attacker: UnitId, _weapon: usize, _cands: &[crate::artillery::HomingCand], _number: usize, _of: usize) -> usize {
        0
    }
    /// The tied ammo bins (p.107): which one explodes (an index into `tied`). Default: the first.
    fn pick_bin(&mut self, _b: &mut Battle, _u: UnitId, _tied: &[(String, String)]) -> usize {
        0
    }
    /// A spot of a unit or a hex. Default: `spot`.
    fn spot_aim(&mut self, b: &mut Battle, u: UnitId, inner: &mut GladiatorBots) -> Option<(Aim, bool)> {
        self.spot(b, u, inner).map(|(t, f)| (Aim::Unit(t), f))
    }
    /// The Devices step of the TAG phase: which chaff pod to fire and where to lay a mine. None = nothing.
    fn device(&mut self, _b: &mut Battle, _u: UnitId, _offer: &crate::chaff::DeviceOffer) -> Option<crate::chaff::DeviceAnswer> {
        None
    }
    /// TAG designation: None = does not designate.
    fn tag(&mut self, _b: &mut Battle, _attacker: UnitId, _cands: &[crate::tag::TagCandidate]) -> Option<(UnitId, &'static str)> {
        None
    }
    /// A person's unit is to be placed before turn 1: where (hex, facing) among the free hexes `good`. None = the engine places it.
    fn deploy(&mut self, _b: &mut Battle, _u: UnitId, _good: &[String]) -> Option<(String, String)> {
        None
    }
    /// Spot for indirect fire.
    fn spot(&mut self, b: &mut Battle, u: UnitId, inner: &mut GladiatorBots) -> Option<(UnitId, bool)> {
        inner.choose_spot(b, u)
    }
}

pub struct HumanBots<C: Controller> {
    /// the normal bots, for every unit nobody controls
    pub inner: GladiatorBots,
    pub ctl: C,
    /// the units a person controls
    pub human: HashSet<UnitId>,
    /// the decision list, in the order the answers were given
    pub log: Vec<Decision>,
    /// the branches of the order list (timeline.rs): who decides from which replay step on; empty in an ordinary game
    pub timeline: std::rc::Rc<std::cell::RefCell<crate::timeline::Control>>,
}

impl<C: Controller> HumanBots<C> {
    /// Does the person decide for unit `u` in `phase` ("move", "fire", "phys")? The person's own units, as a branch of the order list changes it.
    fn is_h(&self, b: &mut Battle, u: UnitId, phase: &str) -> bool {
        self.timeline.borrow_mut().check_resume(b);
        self.timeline.borrow().is_human(b, u, phase, self.human.contains(&u))
    }

    fn person_choice(&mut self, b: &mut Battle, u: UnitId, what: &'static str, phase: &str, text: &str, options: &[String]) -> usize {
        let k = self.ctl.choice(b, u, what, phase, text, options).min(options.len() - 1);
        self.log.push(Decision::Choice { unit: u, kind: what, answer: options[k].clone() });
        k
    }

    /// The deployment hook (`orchestrator::DeployHook`): a person's units are placed by the controller, the rest by the engine.
    pub fn deploy(&mut self, b: &mut Battle, u: UnitId, good: &[String]) -> Option<(String, String)> {
        if !self.is_h(b, u, "deploy") {
            return None;
        }
        let placed = self.ctl.deploy(b, u, good);
        if let Some((h, f)) = &placed {
            self.log.push(Decision::Choice { unit: u, kind: "deploy", answer: format!("{} {}", h, f) });
        }
        placed
    }

    /// A target decision in the log: a unit as `Target`, a hex as a choice.
    fn log_aim(&mut self, unit: UnitId, aim: &Option<Aim>) {
        match aim {
            Some(Aim::Hex(h)) => self.log.push(Decision::Choice { unit, kind: "hex target", answer: h.clone() }),
            other => self.log.push(Decision::Target { unit, target: other.as_ref().and_then(|a| a.unit()) }),
        }
    }

    pub fn new(ctl: C, human: impl IntoIterator<Item = UnitId>) -> Self {
        HumanBots { inner: GladiatorBots, ctl, human: human.into_iter().collect(), log: Vec::new(), timeline: Default::default() }
    }
}

impl<C: Controller> BotSet for HumanBots<C> {
    fn declare_first(&self, b: &Battle, phase: &str) -> Option<UnitId> {
        self.timeline.borrow().meddle_first(b, phase)
    }
    fn choose_foe(&mut self, b: &mut Battle, mover: UnitId) -> Option<UnitId> {
        self.inner.choose_foe(b, mover)
    }

    fn choose_target(&mut self, b: &mut Battle, attacker: UnitId) -> Option<UnitId> {
        if !self.is_h(b, attacker, "fire") {
            return self.inner.choose_target(b, attacker);
        }
        let target = self.ctl.target(b, attacker, &mut self.inner);
        self.log.push(Decision::Target { unit: attacker, target });
        target
    }

    fn choose_aim(&mut self, b: &mut Battle, attacker: UnitId) -> Option<Aim> {
        if !self.is_h(b, attacker, "fire") {
            return self.inner.choose_aim(b, attacker);
        }
        let aim = self.ctl.target_aim(b, attacker, &mut self.inner);
        self.log_aim(attacker, &aim);
        aim
    }

    fn next_secondary_aim(&mut self, b: &mut Battle, attacker: UnitId, primary: &Aim, done: &[Aim]) -> Option<Option<Aim>> {
        if !self.is_h(b, attacker, "fire") {
            return self.inner.next_secondary_aim(b, attacker, primary, done);
        }
        let t = self.ctl.secondary_aim(b, attacker, primary, done, &mut self.inner);
        self.log_aim(attacker, &t);
        Some(t)
    }

    fn hex_declaration(&mut self, b: &mut Battle, ctx: &crate::hex_attack::HexCtx) -> crate::hex_attack::HexChoice {
        if !self.is_h(b, ctx.attacker, "fire") {
            return self.inner.hex_declaration(b, ctx);
        }
        let c = self.ctl.hex_declaration(b, ctx);
        self.log.push(Decision::Choice { unit: ctx.attacker, kind: "hex weapons", answer: format!("{} at hex {}", c.weapons.len(), ctx.hex) });
        c
    }

    fn raise_shield(&mut self, b: &mut Battle, u: UnitId, arms: &[String], phase: &str) -> Option<Option<String>> {
        let key = if phase == "Physical" { "phys" } else if phase == "Movement" { "move" } else { "fire" };
        if !self.is_h(b, u, key) {
            return self.inner.raise_shield(b, u, arms, phase); // a bot's own answer (Hydra), as in a battle of bots alone
        }
        let side = b.units[u].side_name.clone().unwrap_or_default();
        let auto = b.player.unit(&side).and_then(|c| c.shield_mode.clone()).as_deref() == Some("auto");
        let arm = if auto { arms.first().cloned() } else { self.ctl.raise_shield(b, u, arms, phase) };
        self.log.push(Decision::Choice { unit: u, kind: "shield", answer: arm.clone().unwrap_or_else(|| "lowered".to_string()) });
        Some(arm)
    }

    fn pick_bin(&mut self, b: &mut Battle, u: UnitId, tied: &[(String, String)]) -> Option<usize> {
        if !self.is_h(b, u, "heat") {
            return None;
        }
        let k = self.ctl.pick_bin(b, u, tied).min(tied.len().saturating_sub(1));
        self.log.push(Decision::Choice { unit: u, kind: "ammo bin", answer: format!("{}", k) });
        Some(k)
    }

    fn homing_target(&mut self, b: &mut Battle, attacker: UnitId, weapon: usize, cands: &[crate::artillery::HomingCand], number: usize, of: usize) -> usize {
        if !self.is_h(b, attacker, "fire") {
            return 0;
        }
        let k = self.ctl.homing_target(b, attacker, weapon, cands, number, of);
        self.log.push(Decision::Choice { unit: attacker, kind: "homing", answer: format!("{}", k) });
        k
    }

    fn choose_spot_aim(&mut self, b: &mut Battle, u: UnitId) -> Option<(Aim, bool)> {
        if !self.is_h(b, u, "fire") {
            return self.inner.choose_spot(b, u).map(|(t, f)| (Aim::Unit(t), f));
        }
        let r = self.ctl.spot_aim(b, u, &mut self.inner);
        self.log.push(Decision::Choice { unit: u, kind: "spot", answer: format!("{:?}", r) });
        r
    }

    fn next_secondary(&mut self, b: &mut Battle, attacker: UnitId, primary: UnitId, done: &[UnitId]) -> Option<Option<UnitId>> {
        if !self.is_h(b, attacker, "fire") {
            return None;
        }
        let t = self.ctl.secondary(b, attacker, primary, done, &mut self.inner);
        self.log.push(Decision::Target { unit: attacker, target: t });
        Some(t)
    }

    fn fire_pick_active(&mut self, b: &mut Battle) -> bool {
        self.inner.fire_pick_active(b)
    }

    fn fire_pick(&mut self, b: &mut Battle, candidates: &[UnitId]) -> UnitId {
        self.inner.fire_pick(b, candidates)
    }

    /// A person's fire selection (Core p.56, Declaration Order). The order the phase starts with (the bots' own, as always) says whose
    /// side's turn each slot is; at a slot of a person's side the person picks ANY of its units that has not declared yet (`tail`: the
    /// units still to declare, the slot's own first). Nothing is declared by the pick: the unit's own questions follow. One unit left: no question.
    fn fire_slot(&mut self, b: &mut Battle, slot: UnitId, tail: &[UnitId]) -> UnitId {
        if !self.is_h(b, slot, "fire") || !crate::forces::can_select_fire(&b.units[slot]) {
            return slot;
        }
        let team = b.units[slot].team.clone();
        let mine: Vec<UnitId> = tail
            .iter()
            .copied()
            .filter(|&u| b.units[u].team == team && self.is_h(b, u, "fire") && crate::forces::can_select_fire(&b.units[u]))
            .collect();
        if mine.len() < 2 {
            return slot;
        }
        let chosen = self.ctl.fire_order(b, &mine, &mut self.inner);
        assert!(mine.contains(&chosen), "a controller must choose among the units still to declare");
        self.log.push(Decision::FireOrder { chosen });
        chosen
    }

    /// A side with a person's unit among the units still to move lets the person choose which moves next.
    fn move_pick(&mut self, b: &mut Battle, candidates: &[UnitId]) -> Option<UnitId> {
        if !candidates.iter().any(|u| self.is_h(b, *u, "move")) {
            return self.inner.move_pick(b, candidates);
        }
        let chosen = self.ctl.move_order(b, candidates, &mut self.inner);
        assert!(candidates.contains(&chosen), "a controller must choose among the units still to move");
        self.log.push(Decision::MoveOrder { chosen });
        Some(chosen)
    }

    /// The forecast of the move queue never asks a person: the engine's own order stands in.
    fn move_pick_forecast(&mut self, b: &mut Battle, candidates: &[UnitId]) -> Option<UnitId> {
        if candidates.iter().any(|u| self.is_h(b, *u, "move")) {
            return None;
        }
        self.inner.move_pick(b, candidates)
    }

    fn choose_declaration(&mut self, b: &mut Battle, ctx: &DeclCtx, planner: &mut Planner, attacker: UnitId, target: UnitId) -> DeclChoice {
        if !self.is_h(b, attacker, "fire") {
            return self.inner.choose_declaration(b, ctx, planner, attacker, target);
        }
        let choice = self.ctl.declaration(b, ctx, planner, attacker, target, &mut self.inner);
        self.log.push(Decision::Declaration { unit: attacker, target, choice: choice.clone() });
        choice
    }

    fn choose_physical(&mut self, b: &mut Battle, attacker: UnitId, target: UnitId) -> PhysicalChoice {
        if !self.is_h(b, attacker, "phys") {
            return self.inner.choose_physical(b, attacker, target);
        }
        let choice = self.ctl.physical(b, attacker, target, &mut self.inner);
        self.log.push(Decision::Physical { unit: attacker, target, choice: choice.clone() });
        choice
    }

    fn strike_building(&mut self, b: &mut Battle, attacker: UnitId) -> Vec<PhysOption> {
        if !self.is_h(b, attacker, "phys") {
            return Vec::new();
        }
        let picks = self.ctl.strike_building(b, attacker);
        if !picks.is_empty() {
            self.log.push(Decision::Choice { unit: attacker, kind: "strike building", answer: picks.iter().map(|o| o.name.clone()).collect::<Vec<_>>().join(", ") });
        }
        picks
    }

    fn choose_movement(&mut self, b: &mut Battle, mover: UnitId, other: UnitId, moves_first: bool, standup_mp: Option<i64>, entry_edge: Option<&[String]>) -> (Option<Pick>, String, PathGate) {
        if !self.is_h(b, mover, "move") {
            return self.inner.choose_movement(b, mover, other, moves_first, standup_mp, entry_edge);
        }
        let answer = self.ctl.movement(b, mover, other, moves_first, standup_mp, entry_edge, &mut self.inner);
        self.log.push(Decision::Movement { unit: mover, pick: answer.0.clone() });
        answer
    }

    fn records_declared_damage(&self, b: &Battle, attacker: UnitId) -> bool {
        self.inner.records_declared_damage(b, attacker)
    }

    fn reset_assigned(&mut self, b: &mut Battle) {
        self.inner.reset_assigned(b);
    }

    fn start_movement(&mut self, b: &mut Battle) {
        self.inner.start_movement(b);
    }

    fn unit_moved(&mut self, b: &mut Battle, mover: UnitId, start_hex: Option<&str>) {
        self.inner.unit_moved(b, mover, start_hex);
    }

    fn end_of_turn(&mut self, b: &mut Battle) {
        self.inner.end_of_turn(b);
    }

    fn end_movement(&mut self, b: &mut Battle) {
        self.inner.end_movement(b);
    }

    fn manage_heat_equipment(&mut self, b: &mut Battle) {
        self.inner.manage_heat_equipment(b);
    }

    fn choose_assault(&mut self, b: &mut Battle, u: UnitId, offers: &[crate::anti_mech::Offer]) -> Option<usize> {
        if !self.is_h(b, u, "fire") {
            return self.inner.choose_assault(b, u, offers);
        }
        let mut list: Vec<String> = offers.iter().map(|o| format!("{} on {} ({}+)", o.what.word(), b.units[o.target].name_of(), o.tn)).collect();
        list.push("Neither: weapons as usual".to_string());
        let k = self.person_choice(b, u, "assault", "Weapon Attack", "It shares the hex with an enemy: attack at close quarters instead of firing (TW p.220)?", &list);
        Some(k).filter(|k| *k < offers.len())
    }

    fn choose_sweep(&mut self, b: &mut Battle, u: UnitId, arms: &[crate::anti_mech::Sweep]) -> Vec<String> {
        if !self.is_h(b, u, "phys") {
            return self.inner.choose_sweep(b, u, arms);
        }
        let mut sets: Vec<Vec<String>> = arms.iter().map(|a| vec![a.arm.clone()]).collect();
        let mut list: Vec<String> = arms.iter().map(|a| format!("{} ({}+)", a.arm, a.tn)).collect();
        if arms.len() > 1 {
            sets.push(arms.iter().map(|a| a.arm.clone()).collect());
            list.push("Both arms".to_string());
        }
        sets.push(Vec::new());
        list.push("No: another attack".to_string());
        let k = self.person_choice(b, u, "sweep", "Physical", "Infantry swarms it: brush them off instead of another physical attack (TW p.221)? An arm that misses hits the unit itself.", &list);
        sets.swap_remove(k)
    }

    fn choose_unload(&mut self, b: &mut Battle, carrier: UnitId, open: &[UnitId]) -> Option<UnitId> {
        if self.is_h(b, carrier, "move") {
            return crate::types_choice::unload(b, carrier, open);
        }
        self.inner.choose_unload(b, carrier, open)
    }
    fn choose_board(&mut self, b: &mut Battle, carrier: UnitId, open: &[crate::carriers::Berth]) -> Vec<UnitId> {
        if self.is_h(b, carrier, "move") {
            return crate::types_choice::board(b, carrier, open);
        }
        self.inner.choose_board(b, carrier, open)
    }
    fn choose_erratic(&mut self, b: &mut Battle, u: UnitId) -> bool {
        // (a person's drives so when told to while the move is planned, `types_choice`)
        !self.is_h(b, u, "move") && self.inner.choose_erratic(b, u)
    }
    fn choose_clear_jam(&mut self, b: &mut Battle, u: UnitId) -> bool {
        if !self.is_h(b, u, "fire") {
            return self.inner.choose_clear_jam(b, u);
        }
        let mut what: Vec<String> = Vec::new();
        if let Some(v) = b.units[u].vehicle() {
            what.extend(v.turrets.iter().filter(|t| t.jammed && !t.locked).map(|t| format!("its {} is stuck", t.location.to_lowercase())));
            what.extend(v.malfunctions.iter().map(|w| format!("its {} has jammed", b.units[u].items[*w].name)));
        }
        let text = format!("{}. The crew can clear one of these this phase, and fires nothing while it does (TW pp.195-196).", what.join(", and "));
        self.person_choice(b, u, "jam", "Weapon Attack", &text, &["Clear it, fire nothing".to_string(), "Fire on".to_string()]) == 0
    }

    fn choose_spot(&mut self, b: &mut Battle, u: UnitId) -> Option<(UnitId, bool)> {
        if !self.is_h(b, u, "fire") {
            return self.inner.choose_spot(b, u);
        }
        let r = self.ctl.spot(b, u, &mut self.inner);
        self.log.push(Decision::Choice { unit: u, kind: "spot", answer: format!("{:?}", r) });
        r
    }

    fn before_move(&mut self, b: &mut Battle, mover: UnitId) {
        if self.is_h(b, mover, "move") {
            if let Some(a) = self.ctl.before_move(b, mover) {
                self.log.push(Decision::Choice { unit: mover, kind: "before_move", answer: a });
            }
        }
    }

    fn person_boosts(&mut self, b: &mut Battle, mover: UnitId) -> bool {
        self.is_h(b, mover, "move") && self.ctl.decides_boost()
    }

    fn take_boost_failures(&mut self, mover: UnitId) -> Vec<&'static str> {
        self.ctl.take_boost_failures(mover)
    }

    fn wants_stand_up(&mut self, b: &mut Battle, mover: UnitId) -> bool {
        if !self.is_h(b, mover, "move") {
            return true;
        }
        let r = self.ctl.stand_up(b, mover);
        self.log.push(Decision::Choice { unit: mover, kind: "stand_up", answer: r.to_string() });
        r
    }

    fn decides_each_stand(&mut self, b: &mut Battle, mover: UnitId) -> bool {
        self.is_h(b, mover, "move") && self.ctl.decides_each_stand()
    }

    fn stands_walking(&mut self, b: &mut Battle, mover: UnitId) -> bool {
        if !self.is_h(b, mover, "move") {
            return self.inner.stands_walking(b, mover); // a bot's own answer (Hydra), as in a battle of bots alone
        }
        let r = self.ctl.stands_walking(b, mover);
        self.log.push(Decision::Choice { unit: mover, kind: "stand_mode", answer: if r { "Walk" } else { "Run" }.into() });
        r
    }

    fn careful_stand(&mut self, b: &mut Battle, mover: UnitId) -> bool {
        if !self.is_h(b, mover, "move") {
            return false;
        }
        let r = self.ctl.careful_stand(b, mover);
        if r {
            self.log.push(Decision::Choice { unit: mover, kind: "careful_stand", answer: "true".into() });
        }
        r
    }

    fn eject(&mut self, b: &mut Battle, mover: UnitId) -> bool {
        if !self.is_h(b, mover, "move") {
            return false;
        }
        let r = self.ctl.eject(b, mover);
        if r {
            self.log.push(Decision::Choice { unit: mover, kind: "eject", answer: "true".into() });
        }
        r
    }

    fn drop_prone(&mut self, b: &mut Battle, mover: UnitId) -> bool {
        if !self.is_h(b, mover, "move") {
            return false;
        }
        let r = self.ctl.drop_prone(b, mover);
        if r {
            self.log.push(Decision::Choice { unit: mover, kind: "drop_prone", answer: "true".into() });
        }
        r
    }

    fn prone_turn(&mut self, b: &mut Battle, mover: UnitId) -> Option<String> {
        if !self.is_h(b, mover, "move") {
            return None;
        }
        let r = self.ctl.prone_turn(b, mover);
        if let Some(f) = &r {
            self.log.push(Decision::Choice { unit: mover, kind: "prone_turn", answer: f.clone() });
        }
        r
    }

    fn end_phase(&mut self, b: &mut Battle, u: UnitId, weapon_heat: i64) {
        if self.is_h(b, u, "heat") {
            if let Some(a) = self.ctl.end_phase(b, u, weapon_heat) {
                self.log.push(Decision::Choice { unit: u, kind: "end_phase", answer: a });
            }
        }
    }

    fn choose_device(&mut self, b: &mut Battle, u: UnitId, offer: &crate::chaff::DeviceOffer) -> Option<crate::chaff::DeviceAnswer> {
        if !self.is_h(b, u, "fire") {
            return None;
        }
        // a person's unit never gets the bot rule: no answer is "use nothing"
        let r = self.ctl.device(b, u, offer).unwrap_or_default();
        self.log.push(Decision::Choice { unit: u, kind: "device", answer: format!("{:?}", r) });
        Some(r)
    }

    fn choose_tag(&mut self, b: &mut Battle, attacker: UnitId, cands: &[crate::tag::TagCandidate]) -> Option<Option<(UnitId, &'static str)>> {
        if !self.is_h(b, attacker, "fire") {
            return self.inner.choose_tag(b, attacker, cands); // a bot's own TAG choice (BTTT), as in a battle of bots alone
        }
        // nothing to TAG as the unit stands, nor with any twist or arm flip it may declare first (p.53): not asked, the engine goes on as it
        // did before twists were offered (tag.rs designation_units asks a person's unit even when nothing is in reach as it stands)
        let stances = crate::tag::twist_stances(b, attacker);
        let ground_now = crate::tag::hex_targets(b, attacker);
        if cands.is_empty() && ground_now.is_empty() && stances.iter().all(|s| s.cands.is_empty() && s.hexes.is_empty()) {
            return None;
        }
        // TAG is offered only when it could help the team (the owner, 2026-12-03); otherwise the person's unit simply does not designate
        if !crate::spotting::tag_helps_team(b, attacker) && ground_now.is_empty() && stances.iter().all(|s| s.hexes.is_empty()) {
            return Some(None);
        }
        let r = self.ctl.tag(b, attacker, cands);
        self.log.push(Decision::Choice { unit: attacker, kind: "tag", answer: format!("{:?}", r) });
        Some(r)
    }

    fn assign_damage(&mut self, b: &mut Battle, attacker: UnitId, target: UnitId, dmg: f64) {
        self.inner.assign_damage(b, attacker, target, dmg);
    }
}

/// A controller that passes every question to the normal bot: the stand-in for a person in tests, and the reference
/// that a person's units behave as bots until the person answers differently.
pub struct PassThrough;

impl Controller for PassThrough {
    fn move_order(&mut self, b: &mut Battle, candidates: &[UnitId], inner: &mut GladiatorBots) -> UnitId {
        inner.move_pick(b, candidates).unwrap_or_else(|| {
            // the engine's own move index (orchestrator::play_turn)
            let mut best = candidates[0];
            let mut best_v = crate::forces::move_index(b, best);
            for &u in &candidates[1..] {
                let v = crate::forces::move_index(b, u);
                if v > best_v {
                    best = u;
                    best_v = v;
                }
            }
            best
        })
    }
    fn movement(&mut self, b: &mut Battle, mover: UnitId, other: UnitId, moves_first: bool, standup_mp: Option<i64>, entry_edge: Option<&[String]>, inner: &mut GladiatorBots) -> (Option<Pick>, String, PathGate) {
        inner.choose_movement(b, mover, other, moves_first, standup_mp, entry_edge)
    }
    fn target(&mut self, b: &mut Battle, attacker: UnitId, inner: &mut GladiatorBots) -> Option<UnitId> {
        inner.choose_target(b, attacker)
    }
    fn declaration(&mut self, b: &mut Battle, ctx: &DeclCtx, planner: &mut Planner, attacker: UnitId, target: UnitId, inner: &mut GladiatorBots) -> DeclChoice {
        inner.choose_declaration(b, ctx, planner, attacker, target)
    }
    fn physical(&mut self, b: &mut Battle, attacker: UnitId, target: UnitId, inner: &mut GladiatorBots) -> PhysicalChoice {
        inner.choose_physical(b, attacker, target)
    }
}
