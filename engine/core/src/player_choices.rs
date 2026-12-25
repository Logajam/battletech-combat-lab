//! WHAT A PERSON HAS CHOSEN (BattleROM, INTEGRATION__PLAYER_DECISIONS.md Sections 12-16). Not translated from the Python.
//!
//! The engine's stubs and defaults decide a number of things a player decides: which kind of ammunition a weapon fires, how
//! many shots an Ultra / Rotary AC fires, which ammunition bin is drawn from, whether to try to clear a jam, charge a PPC
//! capacitor, use MASC / a supercharger / radical heat sinks / a coolant pod, how many heat sinks stay on, Blue Shield. A
//! unit a person controls has an entry in `PlayerChoices::units` (made by `play_session`); the stubs and defaults look
//! there FIRST and fall back to their own rule when the person has said nothing. A battle with no entry (every simulated
//! battle) is exactly as before.
//!
//! Choices persist until changed: "Once the option is chosen it stays chosen" (the owner, 2026-11-21). Keys are the unit's side
//! name and the weapon's item id (or name where the stub only has the name).
use crate::equipment::ItemId;
use crate::fasthash::{HashMap, HashSet};

#[derive(Clone, Debug, Default)]
pub struct UnitChoices {
    /// pick up a club in this hex instead of firing (R15, pp.56, 79; the owner, 2026-12-12): a person's unit never picks one up by itself
    pub club_pick: Option<bool>,
    /// the limb a prone unit props itself up on to fire (Core p.67, a quad's leg p.238): its weapons cannot fire (the owner, 2026-12-22). None, or a limb
    /// it no longer has: the one whose weapons are worth least
    pub prop: Option<String>,
    /// the shield rule (p.195): "auto" raises it every attack phase, anything else asks (the owner, 2026-12-12: default "choose")
    pub shield_mode: Option<String>,
    /// Which command-console warrior ("A" / "B") the person wants as pilot (Core p.203, Weapons tab dropdown; Batch 4); None = leave it to the stub.
    pub console_pilot: Option<String>,
    /// weapon -> the label of the shot option (munition / guidance / kind) to fire, as `ShotPlan::label` says it
    pub munition: HashMap<ItemId, String>,
    /// weapon -> shots of an Ultra / Rotary AC
    pub shots: HashMap<ItemId, i64>,
    /// weapon -> the ammunition bin it draws from (otherwise the automatic order, `ammo::auto_bin`)
    pub bin: HashMap<ItemId, ItemId>,
    /// jammed weapons to try to clear next turn (by name)
    pub unjam: HashSet<String>,
    /// PPCs whose capacitor is charged instead of firing (by name)
    pub charge: HashSet<String>,
    /// weapons (capacitor PPCs and bombast lasers, by name) that charge on their own whenever they are not fired and not charged yet
    /// (the owner, 2026-12-10: "an auto charge option that activates whenever you don't fire the weapon")
    pub auto_charge: HashSet<String>,
    /// labelled systems ("MASC / supercharger", "radical heat sink system") the person switched on (true) or off (false)
    pub escalating: HashMap<String, bool>,
    /// coolant pods: Some(true) = flush a pod in this turn's Heat Phase, Some(false) = hold. A person's units never flush on
    /// their own (None = hold); a bot's (no entry here) follow the engine's automatic rule. FLUSH (the owner, 2026-12-09): chosen
    /// in the firing phase, for this turn only (cleared after the Heat Phase, with the radical heat sink switch).
    pub coolant: Option<bool>,
    /// the coolant pod the person chose to flush (otherwise the first unused one)
    pub coolant_pod: Option<ItemId>,
    /// the end-of-turn heat the person accepts (the page's heat tolerance, default 4): the End Phase question is asked only
    /// when heat the person could not foresee pushes the unit above it (the owner, 2026-12-09)
    pub heat_tolerance: Option<i64>,
    /// engine critical hits and outside heat when the Weapon Attack Phase began: what comes after it is heat the person could not
    /// foresee (movement-phase heat is already on the heat widget; the owner, 2026-12-09)
    pub fire_engine_hits: Option<i64>,
    pub fire_outside_heat: Option<i64>,
    /// how many heat sinks to leave switched off, when the person set it
    pub sinks_off: Option<i64>,
    pub blue_shield: Option<bool>,
    /// EQUIPMENT MODES (the owner, 2026-12-12, soon plan Batch 2 item 2): the person's vibroblades on (true) or off (false), and whether a retractable
    /// blade is extended in a punch that hits (true, the book's choice made once for the unit) or kept retracted. None = the stub's rule / always extend.
    pub vibro: Option<bool>,
    pub blade_extend: Option<bool>,
    /// a vehicle with a work tool on its front charges with it instead of ramming (TW pp.134-140)
    pub tool_strike: Option<bool>,
    /// minesweeping engineers leave the mines and fire instead (Some(false)); a platoon's suicide implants fire at the end of this turn
    pub sweep: Option<bool>,
    /// a ProtoMech with discharge armor rests its capacitors and keeps its energy weapons (IO p.65)
    pub charge_pause: Option<bool>,
    pub implants: Option<bool>,
    /// ACTIVATED GEAR (Core p.180; P38c, the owner 2026-12-09): the state the person WANTS for each switchable system, by kind
    /// (`equipment_systems::ACTIVATED`). Before the unit's first move it applies at once (the game starts that way); afterwards it
    /// applies in the End Phase, when the rules let a system change.
    pub activated: HashMap<String, bool>,
    /// NOVA CEWS NETWORK (the owner, 2026-12-09): the network name this unit should be in (Some(None) = in none). Set before the
    /// first move it applies at once; afterwards in the End Phase, so the link works from the next turn.
    pub nova_net: Option<Option<String>>,
    /// VOLUNTARY SHUTDOWN (Core p.105; engine pass 2026-11-24): this Heat Phase's request, Some(true) = shut down, Some(false) =
    /// restart (used once, then cleared)
    pub power_request: Option<bool>,
    /// shut down by choice: no restart is tried until the person asks for one (then the usual heat checks, p.105)
    pub held_off: bool,
    /// AN AIMED SHOT the person chose (the owner, 2026-11-26; INTEGRATION__UI_SYNC.md Section 14 I7; Core p.70): (target, location), at an
    /// immobile target only. Set by the fire screen's queries before the target is answered; the declaration at that target uses it.
    pub aimed: Option<(usize, String)>,
    /// a vehicle's, infantry's or converting unit's choices for its next move (`types_choice`)
    pub types: crate::types_choice::TypeChoice,
    /// what the page was offered of them, as the unit stood before any was applied (`types_choice::apply`)
    pub types_offer: serde_json::Value,
}

#[derive(Clone, Debug, Default)]
pub struct PlayerChoices {
    pub units: HashMap<String, UnitChoices>,
}

impl PlayerChoices {
    pub fn is_player(&self, unit: &str) -> bool {
        self.units.contains_key(unit)
    }
    pub fn unit(&self, unit: &str) -> Option<&UnitChoices> {
        self.units.get(unit)
    }
    pub fn unit_mut(&mut self, unit: &str) -> &mut UnitChoices {
        self.units.entry(unit.to_string()).or_default()
    }
}
