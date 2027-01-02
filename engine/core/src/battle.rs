//! The battle: everything that carries from one moment to the next (INTEGRATION__STATE.md). There are NO globals
//! (RUST_PORT trap 6): the units, the board, the dice, the settings, the log and every table the Python keeps in a
//! module live here, and the engine's functions take `&mut Battle` and a `UnitId`.

use crate::fasthash::{IndexMap, IndexSet};

use crate::board_parser::Board;
use crate::config::Config;
use crate::equipment::EquipmentDb;
use crate::mech_state::Mech;

/// A unit = its index in `Battle::units`, fixed for the battle (destroyed units keep their number).
pub type UnitId = usize;

/// The two draws the engine makes (INTEGRATION__rng.BattleRNG).
pub trait Dice {
    /// 2d6, 2-12
    fn roll_2d6(&mut self) -> i64;
    /// 1..=n
    fn pick_number(&mut self, n: i64) -> i64;
    /// how many draws so far (the trace's `dice_used`)
    fn used(&self) -> usize;
    /// dice a bot drew while thinking, in a replay (its decision was recorded, so it does not think now)
    fn skip(&mut self, _count: usize) {
        panic!("this dice source cannot skip draws");
    }
    /// The dice's exact place in their stream, as JSON (MegaMek bridge, `bridge.rs`): None for a source that cannot
    /// be saved. `PcgDice::restore` puts it back.
    fn save(&self) -> Option<serde_json::Value> {
        None
    }
}

/// Plays a recorded dice tape back (`["r", 0, sum]` / `["p", n, k]`); asking for a different kind of draw or a
/// different n than the tape holds panics with the call number - the first-difference detector for dice.
pub struct TapeDice {
    pub calls: Vec<(char, i64, i64)>,
    pub pos: usize,
}

impl TapeDice {
    pub fn new(calls: Vec<(char, i64, i64)>) -> TapeDice {
        TapeDice { calls, pos: 0 }
    }
    pub fn from_json(v: &serde_json::Value) -> TapeDice {
        TapeDice::new(v.as_array().unwrap().iter().map(|c| (c[0].as_str().unwrap().chars().next().unwrap(), c[1].as_i64().unwrap(), c[2].as_i64().unwrap())).collect())
    }
    fn next(&mut self, kind: char, n: i64) -> i64 {
        let c = *self.calls.get(self.pos).unwrap_or_else(|| panic!("dice call {}: asked for ({}, {}) but the tape has ended", self.pos + 1, kind, n));
        if c.0 != kind || c.1 != n {
            panic!("dice call {}: asked for ({}, {}), tape has ({}, {})", self.pos + 1, kind, n, c.0, c.1);
        }
        self.pos += 1;
        c.2
    }
    /// Dice a bot drew while thinking (its decision was recorded, so it does not think now).
    pub fn skip(&mut self, count: usize) {
        self.pos += count;
    }
}

impl Dice for TapeDice {
    fn roll_2d6(&mut self) -> i64 {
        self.next('r', 0)
    }
    fn pick_number(&mut self, n: i64) -> i64 {
        self.next('p', n)
    }
    fn used(&self) -> usize {
        self.pos
    }
    fn skip(&mut self, count: usize) {
        self.pos += count;
    }
}

/// The battle log: what the Python prints (stdout, via config.log) and its stub warnings (stderr). `quiet` > 0 is a
/// dry run: log lines are dropped (config.quiet()).
#[derive(Default, Debug, Clone)]
pub struct Log {
    pub lines: Vec<String>,
    pub stderr: Vec<String>,
    pub quiet: i64,
    /// which of `lines` are bare prints (`Battle::print`): the Python printed them to the screen only, so its replay
    /// record (and the Rust history, history.rs) leaves them out
    pub printed: Vec<usize>,
    /// the battle's event records (events.rs): data written beside the log lines, off unless a caller turns it on
    pub ev: crate::events::EventLog,
}

impl Log {
    pub fn log(&mut self, msg: impl Into<String>) {
        if self.quiet > 0 {
            return;
        }
        self.lines.push(msg.into());
    }
}

/// Counters the Combat Lab reads at the end of a battle (never the rules): per unit, the weapons' shots, hits, damage and the
/// turns they fired in ([fired, hits, damage, turns_fired, last_turn_fired]), kills by weapon fire, and turns standing.
#[derive(Clone, Debug, Default)]
pub struct Tally {
    pub weapons: Vec<IndexMap<String, [f64; 5]>>,
    pub kills: Vec<i64>,
    pub alive: Vec<i64>,
    /// Movement and spacing, per unit (the owner, 2026-11-20; statistics only, never read by the rules):
    /// [hexes moved, turns moved, distance to nearest enemy, turns sampled, distance to its target, turns it had a target,
    ///  mean distance to its allies, turns it had a living ally on the board]. Moved = the straight-line hexes between where the
    /// unit's Movement Phase began and ended; the other distances are taken when the Movement Phase is over.
    pub track: Vec<[f64; 8]>,
}

impl Tally {
    pub fn fit(&mut self, n: usize) {
        if self.kills.len() < n {
            self.weapons.resize_with(n, Default::default);
            self.kills.resize(n, 0);
            self.alive.resize(n, 0);
            self.track.resize(n, [0.0; 8]);
        }
    }
}

/// What a declared attack is at: a unit, or a hex (`decl_math`).
#[derive(Clone, Debug, PartialEq)]
pub enum DeclTarget {
    Unit(UnitId),
    Hex(String),
}

pub struct Battle {
    pub cfg: Config,
    pub tally: Tally,
    /// equipment.json: a read-only table, parsed once for the whole process and shared by every battle
    pub db: &'static EquipmentDb,
    pub log: Log,
    /// What the next replay step is about ({"k": "fire", "unit", "target"}): set just before a mark, taken by `history::History::mark` (REC layer: every
    /// unit's action is its own step). Recording only: nothing reads it back.
    pub step_info: Option<serde_json::Value>,
    /// SPECTATOR PLAYBACK BY DECLARATION (the owner, 2026-12-16: "Turns and thus the animation should happen when a unit declares its action. (So I fire 1.
    /// It fires 1. I don't fire 1. It fires 1.)"): each attack phase slot as it is declared, a hold included (`history::decl_item`), waiting for the play
    /// session to send it to the page (play_session.rs `flush_decl`). None (the default) outside a play session: nothing is collected.
    pub decl_feed: Option<Vec<serde_json::Value>>,
    /// (the replay step the items sent so far follow, how many have followed it): the numbers `flush_decl` gives them
    pub decl_at: (usize, usize),
    pub dice: std::cell::RefCell<Box<dyn Dice>>,
    pub units: Vec<Mech>,
    pub board: Board,
    /// stubs.py: how many times each stub ran this battle
    pub stub_counts: IndexMap<String, i64>,
    /// smoke.py: labels with smoke now
    pub smoky: IndexSet<String>,
    /// smoke made by this phase's shots: it is in nobody's way before the next phase (smoke.rs `settle`; Core p.190)
    pub smoke_to_come: Vec<crate::smoke::ToCome>,
    /// hexes on fire (Core p.123; Inferno IV rounds); hex_munitions.rs
    pub fires: IndexSet<String>,
    /// hex_attack.rs: heat and inferno missiles put into each hex this Ranged Attack Phase (hex, heat, missiles), toward setting it alight
    /// at the end of the phase (Core p.123)
    pub hex_ignition: Vec<(String, i64, i64)>,
    /// heat owed by units whose AMS engaged an Apollo saturation salvo at a hex this phase (hex_attack.rs `saturation_hit`); added to their reports at its end
    pub ams_heat_owed: Vec<(UnitId, i64)>,
    /// spotting.rs: this turn's spots of a HEX for indirect fire (a person's; Core p.70)
    pub hex_spots: Vec<crate::spotting::HexSpot>,
    /// a person's TAG at a bare hex, handed from the question to `tag::designation_units` (tag.rs)
    pub tag_hex_pick: Option<String>,
    /// attack_resolution.rs: the units whose turn in this Ranged Attack Phase is over (fired or held fire); a person's spotting
    /// action (spotting.rs) reads it
    pub ranged_acted: Vec<UnitId>,
    /// units whose shield was raised in this turn's Movement Phase (p.195; the owner, 2026-12-12): it stays up through the ranged phase, and a charge counts a shield only then
    pub shield_moved: Vec<UnitId>,
    /// this Ranged Attack Phase's declarations so far, for the board's arrows: (attacker, target, [(weapon, target number)]). No rolls, no
    /// results: those wait until every unit has declared. Cleared when the phase ends.
    /// the hexes each unit passed through in this turn's move, kept only in a game with a person in it (the page draws them as faint lines)
    pub moved_route: std::collections::BTreeMap<UnitId, Vec<String>>,
    /// A unit that goes on moving after a stand, a fall or a mine, and how many of the MP it has left are WALKING points: a move that costs no more
    /// is a Walk, a dearer one a Run. Core pp.44, 51: the mode is declared before the first attempt to stand and holds for the rest of the move, so
    /// `declared_walk` gives all the MP left (declared a walk) or -1 (declared a run). While a person plans, before anything is declared, it is the
    /// walking MP less the 2 the stand costs. Read by every search given a `standup_mp`; None = a run.
    pub stand_walk: Option<(UnitId, i64)>,
    /// a minefield HIT the unit that has just entered a hex (set by `hex_munitions::trigger`; the walk reads and clears it: the move stops there so its
    /// player can replan, orchestrator.rs `mine_replan`)
    pub mine_hit: bool,
    /// the way (0-5) the unit now moving was heading when it entered the hex it is in: where a 'Mech it runs into there is pushed (`domino`, Core p.114)
    pub came: Option<i64>,
    pub fire_declared: Vec<(UnitId, UnitId, Vec<(String, i64)>)>,
    /// the leg and swarm attacks declared this Weapon Attack Phase (`anti_mech`)
    pub assaults: Vec<(UnitId, UnitId, crate::anti_mech::Assault)>,
    /// the last blow a vehicle took: what infantry inside takes with a Cargo/Infantry critical hit (TW p.194)
    pub blow: (i64, crate::mech_state::DamageType),
    /// the damage two, three... hexes out from the next shell to land (`artillery::wide_blast`; taken by `area_strike`)
    pub blast_far: &'static [i64],
    /// did the move being made end before its planned hex (a fall, a slide): nobody gets off then (TW p.225)
    pub cut_short: bool,
    /// every weapon declared this phase with its number in named items (the owner, 2026-12-12: the full math of other units' attacks and of
    /// attacks at hexes): (attacker, target unit or hex label, weapon name, number, parts). Never rolls.
    pub decl_math: Vec<(UnitId, DeclTarget, String, i64, crate::tn_parts::Parts)>,
    /// minefields laid by thunder rounds (Core p.156); hex_munitions.rs
    pub minefields: Vec<crate::hex_munitions::Minefield>,
    /// chaff clouds and fired pods (TO:AUE p.111); chaff.rs
    pub chaff: crate::chaff::ChaffState,
    /// hazards.py: labels whose magma crust broke this battle (put back at the next battle start)
    pub broken_crust: Vec<String>,
    /// CORE_BUILDINGS: this phase's damage to buildings, and which have come down (buildings.rs)
    pub buildings: crate::buildings::State,
    /// clubs.py: hex label -> severed limbs lying there
    pub limbs_on_ground: IndexMap<String, i64>,
    pub turn: i64,
    /// config.PILOTING as piloting_rolls reads it: the Python sets the one global to a mech's own skill around each call
    /// (attack_resolution._with_piloting)
    pub piloting: i64,
    /// The unit whose Piloting is set by `with_piloting` now: the PSR lines name it (the owner, 2026-12-09: "PSR's in the log are still missing labels that let you know which unit is taking the PSR")
    pub psr_unit: Option<UnitId>,
    /// the shot being resolved fires armor-piercing rounds: its critical modifier, for a vehicle's hit (`vehicle_crits::Shot`)
    pub shot_ap: Option<i64>,
    /// is the attack being resolved a torpedo's?
    pub shot_torpedo: bool,
    /// the shot being resolved comes from under water: a ship on the surface it damages is breached as easily as a boat below (TW p.198)
    pub shot_below: bool,
    /// the named items of the modifier the NEXT `roll_psrs` is given (the owner, 2026-12-10, GATOR for every calculated number); taken by that roll
    pub psr_items: crate::tn_parts::Parts,
    /// hazards._IN_PHASE
    pub hazards_in_phase: bool,
    /// the decision seam in replay mode (INTEGRATION__decisions): the recorded bot answers
    pub replay: Option<Replay>,
    /// legate.py's module state (plans, rates, shares, peril caches)
    pub legate: crate::legate::LegateState,
    /// weapon_selection._FIRE_CONTROL: another bot's fire control while it thinks
    pub fire_ctl: Option<crate::princess_fire::FireControl>,
    pub princess: crate::princess_fire::PrincessState,
    /// hydra.rs: the third bot's memory for this battle
    pub hydra: crate::hydra::HydraState,
    /// Movement Phase: the units still to move after the current mover, in the expected order (playout::move_queue;
    /// session 25, Hydra's S5a). Read only by bots; empty outside the Movement Phase.
    pub move_queue: Vec<UnitId>,
    /// Physical Attack Phase: the 'Mechs a push has been declared against this phase (p.83: a 'Mech is the target of
    /// only one charge, DFA or push a turn). Emptied at the start of each Physical Attack Phase.
    pub pushed_this_phase: Vec<UnitId>,
    /// spotting.rs: this turn's spots for indirect fire (TAG hits and declared spotters); remade each Ranged Attack Phase
    pub spots: Vec<crate::spotting::Spot>,
    /// spotting.rs: (attacker, target) pairs attacked INDIRECTLY this Ranged Attack Phase (no Artemis bonus, p.70)
    pub indirect_pairs: Vec<(UnitId, UnitId)>,
    /// Narc-guided indirect fire this phase (Core p.70, p.193; code review G-A2): (attacker, target, the change of number a Narc-munition
    /// shot takes against the attack's base number, true when ONLY Narc munitions may fire: no spotter)
    pub narc_indirect: Vec<(UnitId, UnitId, i64, bool)>,
    /// artillery.rs: distant Arrow IV / Thumper / Sniper shots in flight (they land next turn, p.182)
    pub pending_artillery: Vec<crate::artillery::PendingStrike>,
    /// split_fire.rs: each attacker's primary target, weapons and heat declared so far this Ranged Attack Phase
    pub split_fire: Vec<crate::split_fire::SplitState>,
    /// Princess's distant-artillery aims this turn (princess_artillery.rs; a bot's working memory, not saved with a state)
    pub distant_aims: Vec<crate::princess_artillery::Aim>,
    /// what a person has chosen for the units they control (player_choices.rs); empty in a simulated battle
    pub player: crate::player_choices::PlayerChoices,
    /// each team's own settings (TEAM_SETTINGS; team_settings.rs): (team, settings; None while they stand in `cfg`)
    pub team_cfgs: Vec<(String, Option<Config>)>,
    /// the last Initiative roll's throws, round by round (a tie re-rolls among the tied teams, p.39): the turn's Initiative log
    /// line shows them (the owner, 2026-11-24: "The dice rolls to determine initiative every turn should be shown")
    pub initiative_throws: Vec<Vec<(String, i64)>>,
    /// The optional Initiative Die (Core p.39, switch INITIATIVE_DIE): each holding side's bonus, 1-6 (forces::turn_initiative_order)
    pub initiative_die: crate::fasthash::IndexMap<String, i64>,
    /// INTEGRATION__los_cache: lines of sight the bots asked about, (from, to, heights) -> answer (None = the line runs
    /// off the board). Speed only: emptied whenever the board changes (`board_changed`).
    /// finished movement tables (`movement_table`); speed only, emptied when the board changes
    pub table_memo: std::cell::RefCell<crate::fasthash::HashMap<TableKey, std::sync::Arc<crate::pathfinder::MovementTable>>>,
    /// `move_options::reduced_options` answers for a unit whose move is only being thought about; speed only, emptied when the board changes
    pub reach_memo: std::cell::RefCell<Vec<(crate::move_options::ReachKey, std::sync::Arc<crate::move_options::Reached>)>>,
    /// the route a person is drawing, waypoint by waypoint (`drawn_route::chains`); speed only, emptied when the board changes
    pub drawing: std::cell::RefCell<Option<crate::drawn_route::Drawing>>,
    /// where a jump of so many MP from a hex may come down (`jump_states`); speed only, emptied when the board changes
    pub jump_memo: std::cell::RefCell<Vec<((i64, i64, i64), std::sync::Arc<JumpStates>)>>,
    /// `move_options::walk_on` answers for the units still coming onto the board; speed only, emptied when the board changes and when a turn starts
    pub walk_on_memo: std::cell::RefCell<Vec<(crate::move_options::WalkOnKey, std::sync::Arc<crate::move_options::WalkOn>)>>,
    pub los_memo: std::cell::RefCell<crate::fasthash::HashMap<((i64, i64), (i64, i64), crate::los::Height, crate::los::Height), Option<crate::move_eval::PairInfo>>>,
    /// the older generation of `los_memo` (move_eval.rs `pair_info`): when `los_memo` fills, it becomes this and the old one is dropped; a line
    /// found here moves back. Speed only, emptied with it when the board changes.
    /// `move_select::future_damage` answers kept for the rest of the phase, (attacker, target) -> (fingerprint of both units, answer); speed only
    /// (the ledger asks it for every unit at every move decision). Emptied when a phase starts (`event_phase`).
    pub fd_memo: std::cell::RefCell<crate::fasthash::HashMap<(UnitId, UnitId), (u64, f64)>>,
    /// the units whose gear reaches over a shot between two others (`move_select::far_reaching`), worked out at the first asking
    pub far_reaching: std::cell::RefCell<Option<std::rc::Rc<Vec<UnitId>>>>,
    pub los_old: std::cell::RefCell<crate::fasthash::HashMap<((i64, i64), (i64, i64), crate::los::Height, crate::los::Height), Option<crate::move_eval::PairInfo>>>,
}

/// (x, y, facing) a jump may end in -> hexes jumped.
pub type JumpStates = crate::fasthash::IndexMap<(i64, i64, i64), i64>;

/// `Battle::table_memo`'s key: (x, y, facing, MP budget, backward MP, level limit, blocked hexes sorted).
pub type TableKey = (i64, i64, i64, i64, Option<i64>, crate::terrain_rules::GroundLimit, Vec<(i64, i64)>);
/// The most tables `Battle::table_memo` holds before it is emptied (it just refills). 50, from 400 (stress test CR-STRESS-1,
/// 2026-12-21): every access of a 16v16 and a 32v32 battle was recorded and replayed, and a table is reused only after 400 to 800
/// OTHER tables, so a cache of 400 hit 2 % (and 0.8 %) and one of 50 hit the same; turn time did not change, memory at turn 6
/// dropped from 138 to 80 MB. A cache of 1,000 would hit 50 % but did not make turns measurably faster.
pub const TABLE_MEMO_MAX: usize = 50;

/// decisions.json played back: each bot decision of the battle, in the order the engine asks for them.
pub struct Replay {
    pub records: Vec<serde_json::Value>,
    pub cursor: usize,
}

impl Battle {
    /// The walking points among the MP `u` has left after a stand (`stand_walk`): -1 = none, the rest of its move is a run.
    pub fn stand_walk_of(&self, u: UnitId) -> i64 {
        self.stand_walk.filter(|x| x.0 == u).map_or(-1, |x| x.1)
    }

    /// Call after any change to a hex of the board (smoke, magma crust): remembered lines of sight are dropped.
    pub fn board_changed(&mut self) {
        self.los_memo.borrow_mut().clear();
        self.los_old.borrow_mut().clear();
        self.table_memo.borrow_mut().clear();
        self.reach_memo.borrow_mut().clear();
        self.jump_memo.borrow_mut().clear();
        *self.drawing.borrow_mut() = None;
        self.walk_on_memo.borrow_mut().clear();
        self.board.psr_terrain = Default::default();
        self.board.hazard_terrain = Default::default();
    }

    /// The hexes behind a unit whose move is being taken up again after something broke it off (a mine, a sideslip, a building that came down): 0 for any
    /// other. A 'Mech counts its own otherwise (`orchestrator::after_fall_midmove`).
    pub fn hexes_behind(&self, u: UnitId) -> i64 {
        if self.stand_walk.is_some_and(|x| x.0 == u) && crate::convert::driven(&self.units[u]) { self.units[u].move_fc } else { 0 }
    }

    /// `mech_state::ground_limit` for the move the unit is in the middle of: every search, count and walk of it takes the limit from here, so that all of
    /// them ask for the same sideslip rolls.
    pub fn ground_limit(&self, u: UnitId) -> crate::terrain_rules::GroundLimit {
        let limit = crate::mech_state::ground_limit(&self.units[u]);
        if limit.sideslips() { crate::terrain_rules::GroundLimit { behind: self.hexes_behind(u), ..limit } } else { limit }
    }

    /// `combat::build_jump_states` from a unit's own hex, kept: a bot asks it four times over one move, and once more for every unit that thinks about it.
    pub fn jump_states(&self, x: i64, y: i64, jump_mp: i64) -> std::sync::Arc<JumpStates> {
        let fresh = || std::sync::Arc::new(crate::combat::build_jump_states(&self.board, x, y, jump_mp).unwrap());
        let kept = self.jump_memo.borrow().iter().find(|(k, _)| *k == (x, y, jump_mp)).map(|(_, s)| s.clone());
        if let Some(got) = kept {
            if crate::fasthash::check_caches() {
                assert!(got.iter().eq(fresh().iter()), "the kept jumps from ({}, {}) went stale", x, y);
            }
            return got;
        }
        let got = fresh();
        let mut memo = self.jump_memo.borrow_mut();
        if memo.len() >= self.units.len().max(4) {
            memo.remove(0);
        }
        memo.push(((x, y, jump_mp), got.clone()));
        got
    }

    /// The movement search of one kind of mover on this battle's board, for a caller that needs many tables of it and keeps none (`movement_table` for one).
    pub fn search<'a>(&'a self, level_limit: crate::terrain_rules::GroundLimit, blocked: &'a crate::fasthash::HashSet<(i64, i64)>) -> crate::pathfinder::Search<'a> {
        crate::pathfinder::Search::new(&self.board, level_limit, blocked)
    }

    /// pathfinder.build_movement_table on this battle's board (no parent links), each distinct search done once and
    /// kept until the board changes - the Python's finished-table cache. The blocked hexes are part of the key.
    #[allow(clippy::too_many_arguments)]
    pub fn movement_table(&self, x: i64, y: i64, facing: i64, budget: i64, backward_mp: Option<i64>, level_limit: crate::terrain_rules::GroundLimit, blocked: &crate::fasthash::HashSet<(i64, i64)>) -> std::sync::Arc<crate::pathfinder::MovementTable> {
        // what a mover may do with buildings is no part of a search on a board that has none to enter (it would only split the kept tables)
        let level_limit = if self.board.interiors { level_limit } else { crate::terrain_rules::GroundLimit { buildings: Default::default(), ..level_limit } };
        let mut hexes: Vec<(i64, i64)> = blocked.iter().copied().collect();
        hexes.sort();
        let key = (x, y, facing, budget, backward_mp, level_limit, hexes);
        if let Some(t) = self.table_memo.borrow().get(&key) {
            return t.clone();
        }
        let _m = crate::memtag::scope("table_memo");
        let table = std::sync::Arc::new(crate::pathfinder::build_movement_table(x, y, facing, budget, Some(&self.board), backward_mp, level_limit, false, blocked).unwrap());
        let mut memo = self.table_memo.borrow_mut();
        if memo.len() >= TABLE_MEMO_MAX {
            memo.clear();
        }
        memo.insert(key, table.clone());
        table
    }

    pub fn new(cfg: Config, board: Board, mut units: Vec<Mech>, dice: Box<dyn Dice>) -> Battle {
        crate::flight::ready(&board, &mut units);
        // an Omni 'Mech's handholds are for battle armor (TW p.227): with no infantry about, its saved state is what it always was
        if units.iter().all(|m| m.infantry().is_none()) {
            units.iter_mut().for_each(|m| m.omni = false);
        }
        crate::vehicle_move::ready(&cfg, &mut units);
        crate::hybrid_buildings::ready(&cfg, &mut units);
        crate::proto::muster(&cfg, &mut units);
        let piloting = if cfg.has("PILOTING") { cfg.i("PILOTING") } else { 5 };
        let team_cfgs = crate::team_settings::build(&cfg);
        Battle {
            cfg,
            tally: Tally::default(),
            db: EquipmentDb::shared(),
            log: Log::default(),
            step_info: None,
            decl_feed: None,
            decl_at: (0, 0),
            dice: std::cell::RefCell::new(dice),
            units,
            board,
            stub_counts: IndexMap::default(),
            smoky: IndexSet::default(),
            smoke_to_come: Vec::new(),
            fires: IndexSet::default(),
            hex_ignition: Vec::new(),
            ams_heat_owed: Vec::new(),
            hex_spots: Vec::new(),
            tag_hex_pick: None,
            ranged_acted: Vec::new(),
            shield_moved: Vec::new(),
            moved_route: Default::default(),
            stand_walk: None,
            mine_hit: false,
            came: None,
            fire_declared: Vec::new(),
            assaults: Vec::new(),
            blow: (0, crate::mech_state::DamageType::Physical),
            blast_far: &[],
            cut_short: false,
            decl_math: Vec::new(),
            minefields: Vec::new(),
            chaff: Default::default(),
            broken_crust: Vec::new(),
            buildings: Default::default(),
            limbs_on_ground: IndexMap::default(),
            turn: 0,
            piloting,
            psr_unit: None,
            shot_ap: None,
            shot_torpedo: false,
            shot_below: false,
            psr_items: Vec::new(),
            hazards_in_phase: false,
            replay: None,
            legate: Default::default(),
            fire_ctl: None,
            princess: Default::default(),
            hydra: Default::default(),
            move_queue: Vec::new(),
            pushed_this_phase: Vec::new(),
            spots: Vec::new(),
            indirect_pairs: Vec::new(),
            narc_indirect: Vec::new(),
            pending_artillery: Vec::new(),
            split_fire: Vec::new(),
            distant_aims: Vec::new(),
            player: Default::default(),
            team_cfgs,
            initiative_throws: Vec::new(),
            initiative_die: Default::default(),
            los_memo: Default::default(),
            fd_memo: Default::default(),
            far_reaching: Default::default(),
            los_old: Default::default(),
            table_memo: Default::default(),
            reach_memo: Default::default(),
            jump_memo: Default::default(),
            drawing: Default::default(),
            walk_on_memo: Default::default(),
        }
    }

    pub fn roll_2d6(&self) -> i64 {
        self.dice.borrow_mut().roll_2d6()
    }
    pub fn pick_number(&self, n: i64) -> i64 {
        self.dice.borrow_mut().pick_number(n)
    }
    pub fn log(&mut self, msg: impl Into<String>) {
        self.log.log(msg);
    }
    /// a bare `print` (not config.log): never dropped by a dry run's quiet
    pub fn dice_used(&self) -> usize {
        self.dice.borrow().used()
    }
    pub fn print(&mut self, msg: impl Into<String>) {
        self.log.printed.push(self.log.lines.len());
        self.log.lines.push(msg.into());
    }
    /// `stubs._warn`: counts the stub and prints its warning to stderr.
    pub fn warn_stub(&mut self, name: &str, msg: &str) {
        *self.stub_counts.entry(name.to_string()).or_insert(0) += 1;
        self.log.stderr.push(format!("STUB: {} - {}", name, msg));
    }
    /// `mech_state.is_destroyed(mech)` (reads config.FIGHT_TO_THE_DEATH).
    pub fn is_destroyed(&mut self, u: UnitId) -> bool {
        let ttd = self.cfg.has("FIGHT_TO_THE_DEATH") && self.cfg.b("FIGHT_TO_THE_DEATH");
        let gone = crate::mech_state::is_destroyed(&mut self.units[u], ttd);
        if gone && self.log.ev.on {
            self.note_destroyed(u);
        }
        gone
    }
    pub fn unit_index(&self, side_name: &str) -> UnitId {
        self.units.iter().position(|u| u.side_name.as_deref() == Some(side_name)).unwrap_or_else(|| panic!("no unit {}", side_name))
    }
}

impl Battle {
    /// `decisions.decide(kind, ctx, compute)` in REPLAY mode: the recorded answer for the next decision (checked against
    /// the kind and who it is about), after skipping the dice the bot drew and printing the log lines and stub warnings
    /// its thinking printed. Returns the recorded value (JSON, rt-encoded).
    pub fn decide(&mut self, kind: &str, who: &str) -> serde_json::Value {
        let rp = self.replay.as_mut().expect("no replay loaded");
        let n = rp.cursor;
        assert!(n < rp.records.len(), "decision {}: asked for {} {} but the record has ended", n + 1, kind, who);
        let rec = rp.records[n].clone();
        if rec["kind"].as_str().unwrap() != kind || rec["who"].as_str().unwrap() != who {
            panic!("decision {}: asked for {} {}, record has {} {} (phase {})", n + 1, kind, who, rec["kind"], rec["who"], rec["phase"]);
        }
        rp.cursor += 1;
        self.dice.borrow_mut().skip(rec["dice_drawn"].as_u64().unwrap() as usize);
        for line in rec["log"].as_array().unwrap() {
            self.log(line.as_str().unwrap());
        }
        for s in rec["stubs"].as_array().unwrap() {
            let (name, msg) = (s[0].as_str().unwrap().to_string(), s[1].as_str().unwrap().to_string());
            self.warn_stub(&name, &msg);
        }
        rec["value"].clone()
    }
}

impl Battle {
    /// `_with_piloting(mech, fn)`: piloting_rolls reads one global PILOTING; set it to this mech's own skill for the call.
    /// The level unit `u`'s base would be at in hex `label`: the ground, or for a unit that rides on it the water's surface (`los::Rides`).
    pub fn level_at(&self, u: UnitId, label: &str) -> i64 {
        self.units[u].height().rides.base(&self.board.hexes[label])
    }

    pub fn with_piloting<R>(&mut self, u: UnitId, f: impl FnOnce(&mut Battle) -> R) -> R {
        let saved = (self.piloting, self.psr_unit);
        self.piloting = self.units[u].piloting;
        self.psr_unit = Some(u);
        let r = f(self);
        (self.piloting, self.psr_unit) = saved;
        r
    }
}
