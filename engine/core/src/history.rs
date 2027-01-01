//! COMBAT LAB CL2 (INTEGRATION__COMBAT_LAB_SPECS.md): a battle's full history, written by the Rust engine - what the
//! replay page draws. The same record the Python wrote for its replay pages (`INTEGRATION__replay.py`), key for key,
//! so `INTEGRATION__replay_viewer.html` shows a Rust battle unchanged:
//!
//! ```text
//! {"sim", "seed" (text: seeds pass JavaScript's exact-integer limit),
//!  "mechs": {label: {name, bot, tons, gunnery, piloting, max_hp, locations, max: {loc: [armor, rear, structure]}}},
//!  "teams": {label: team}, "team_order": [team, ...],
//!  "board": {width, height, hexes: {label: {"l": level, "f": {feature: first param}, "b": 1 if a building, "x": the sides a road leaves by}}},
//!  "steps": [{"turn", "phase", "state": {label: UNIT STATE, only of the units that CHANGED since the step before}, "log": [lines since the last step]}],
//!  "result": {"winner", "turns", "causes": {label: cause of death or null}}}
//! UNIT STATE = {hex, facing, twist, prone, shutdown, destroyed, heat, hp, pilot_hits,
//!               locs: {loc: [armor, rear, structure, destroyed]}}
//! ```
//!
//! A step is one point of the turn (the orchestrator's `Marks`): "Deployment", each unit's "<label> moves", "Ranged
//! attacks", "Physical attacks", "Heat and end phase"; log lines written after the last of them go to a final
//! "Battle over" step. A battle is (setup, seed): the same pair always gives the same history, so the Lab keeps only
//! seeds and re-makes a history when one is asked for (`Scenario::run_history`).
//!
//! DIFFERENTIAL STATE (the owner, 2026-12-31: "it needs to be using differential changes"): the first step holds every
//! unit, each later one only the units whose state differs from the step before (whole units, not single fields). A reader
//! carries the others forward (the pages: replay_handover.js `fullStates`; INTEGRATION__replay_viewer.html has its own).
//! Whole states at every step made a 68-turn, 51-unit record 72 million characters, 65 million of them repeats.
//! The live feed (`feed_item`) sends the same steps. The heat maps are the same: null when unchanged since the step before.
//!
//! RECORDING CHANGES NOTHING: it only reads. Whether a unit is destroyed is asked of a copy (`mech_state::is_destroyed`
//! marks the unit it is asked about), so the battle draws the same dice with or without a history.
use serde_json::{json, Map, Value};

use crate::battle::Battle;
use crate::results::BattleResult;

/// A history being recorded: `mark` at every step, `finish` at the end.
pub struct History {
    data: Map<String, Value>,
    steps: Vec<Value>,
    /// every unit's state at the last step marked: what the next step is compared with, and what the live feed sends
    now: Map<String, Value>,
    /// one entry per step (Combat Lab, CL21): Princess's team heat maps and each unit's reach at that step; null = as the step before
    heat: Vec<Value>,
    heat_last: Value,
    /// how many of the battle's log lines are in a step already
    logged: usize,
    /// how many of the battle's event records are in a step already
    ev_done: usize,
    /// REC layer: how many order-list events (play_session `RecordingLink`) had been recorded when the next step is marked; set by the caller
    /// before each mark (a battle with no person in it leaves it 0). Written into every step as "orders".
    pub orders: usize,
}

impl History {
    /// Starts the record of battle number `sim` (its place in the batch) on `seed`, before the battle starts.
    pub fn new(sim: u64, seed: u64) -> History {
        let mut data = Map::new();
        data.insert("sim".into(), json!(sim));
        data.insert("seed".into(), json!(seed.to_string()));
        History { data, steps: Vec::new(), now: Map::new(), heat: Vec::new(), heat_last: Value::Null, logged: 0, ev_done: 0, orders: 0 }
    }

    /// The `Marks` hook: one step, the units as they are now and the log lines since the last step. The first step
    /// (Deployment) also writes the header: units, teams and board. Takes `b.step_info` (what the step is about: set by the orchestrator
    /// just before a mark, see `Battle::step_info`).
    pub fn mark(&mut self, b: &mut Battle, turn: i64, phase: &str) {
        let info = b.step_info.take();
        self.push_step(b, turn, phase, info);
    }

    fn push_step(&mut self, b: &Battle, turn: i64, phase: &str, info: Option<Value>) {
        if !self.data.contains_key("mechs") {
            self.header(b);
        }
        let mut state = Map::new();
        for u in 0..b.units.len() {
            let (name, unit) = (label(b, u), unit_state(b, u));
            if self.now.get(&name) != Some(&unit) {
                state.insert(name.clone(), unit.clone());
                self.now.insert(name, unit);
            }
        }
        // config.log's lines only: a bare print went to the screen, not to the Python's replay record
        let lines: Vec<&String> = (self.logged..b.log.lines.len()).filter(|i| !b.log.printed.contains(i)).map(|i| &b.log.lines[i]).collect();
        self.logged = b.log.lines.len();
        let mut step = json!({"turn": turn, "phase": phase, "state": state, "log": lines});
        // REC layer: what the step is about (k = deploy | move | fire | phys | fire_end | phys_end | heat | over; unit and target as labels), the
        // order-list position, and the slice of the event records written since the last step ("ev": [from, to) into "events")
        let (mut k, mut unit, mut target) = (None, None, None);
        if let Some(i) = &info {
            k = i["k"].as_str().map(String::from);
            unit = i["unit"].as_u64().map(|u| label(b, u as usize));
            target = i["target"].as_u64().map(|u| label(b, u as usize));
        }
        let k = k.unwrap_or_else(|| match phase {
            "Deployment" => "deploy",
            "Ranged attacks" => "fire_end",
            "Physical attacks" => "phys_end",
            "Heat and end phase" => "heat",
            "Battle over" => "over",
            _ => "other",
        }.to_string());
        step["k"] = json!(k);
        if !b.fires.is_empty() || !b.minefields.is_empty() || !b.chaff.sensors.is_empty() || !b.chaff.hex_pods.is_empty() || !b.buildings.down.is_empty() || b.board.hexes.values().any(|h| h.smoke.is_some()) {
            step["fx"] = effects(b);   // fire, mines and smoke on the board at this step (the replay draws them)
        }
        if let Some(u) = unit {
            step["unit"] = json!(u);
        }
        if let Some(t) = target {
            step["target"] = json!(t);
        }
        step["orders"] = json!(self.orders);
        if b.log.ev.on {
            let n = b.log.ev.list.len();
            step["ev"] = json!([self.ev_done, n]);
            self.ev_done = n;
        }
        self.steps.push(step);
        let heat = heat_now(b);
        if heat == self.heat_last {
            self.heat.push(Value::Null);
        } else {
            self.heat_last = heat.clone();
            self.heat.push(heat);
        }
    }

    /// SPECTATOR PLAYBACK: the step just marked, for the page while the battle goes on: {"i": its number, "step", "events": the event
    /// records of its "ev" slice}; with `head`, also {"head": units, teams, team order, board} (what a page with no units of its own
    /// draws the map from). Reads only.
    pub fn feed_item(&self, b: &Battle, head: bool) -> Value {
        let Some(step) = self.steps.last() else { return Value::Null };
        let mut item = json!({"i": self.steps.len() - 1, "step": step});
        if let (Some(f), Some(t)) = (step["ev"][0].as_u64(), step["ev"][1].as_u64()) {
            let list = &b.log.ev.list;
            let from = (f as usize).min(list.len());
            item["events"] = Value::Array(list[from..(t as usize).min(list.len())].iter().enumerate().map(|(i, e)| event_with_index(b, e, from + i)).collect());
        }
        if head {
            item["head"] = json!({"mechs": self.data.get("mechs"), "teams": self.data.get("teams"), "team_order": self.data.get("team_order"), "board": self.data.get("board"), "seed": self.data.get("seed")});
        }
        item
    }

    /// How many replay steps have been marked.
    pub fn len(&self) -> usize {
        self.steps.len()
    }

    /// Has no step been marked yet?
    pub fn is_empty(&self) -> bool {
        self.steps.is_empty()
    }

    /// The record SO FAR, without ending it (REC layer: a game parked at a question; the replay overlay reads this). Changes nothing.
    pub fn snapshot(&self, b: &Battle) -> Value {
        let mut data = self.data.clone();
        data.insert("steps".into(), Value::Array(self.steps.clone()));
        if self.heat.iter().any(|h| !h.is_null() || h["maps"].as_object().is_none_or(|m| m.is_empty())) {
            data.insert("heat".into(), Value::Array(self.heat.clone()));
        }
        if b.log.ev.on {
            data.insert("events_version".into(), json!(crate::events::EVENT_VERSION));
            data.insert("events".into(), crate::events::events_json(b));
        }
        data.insert("partial".into(), json!(true));
        Value::Object(data)
    }

    /// The finished record. Log lines written after the last step (the battle's end) make a "Battle over" step.
    pub fn finish(mut self, b: &Battle, result: &BattleResult) -> Value {
        if (self.logged..b.log.lines.len()).any(|i| !b.log.printed.contains(&i)) {
            self.push_step(b, result.turns_taken, "Battle over", None);
        }
        let causes: Map<String, Value> = result.units.iter().map(|(k, s)| (k.clone(), json!(s.cause_of_death))).collect();
        self.data.insert("steps".into(), Value::Array(self.steps));
        // the heat maps ride beside the steps (a separate list, same length), only when some team has Princess units
        if self.heat.iter().any(|h| !h.is_null() || h["maps"].as_object().is_none_or(|m| m.is_empty())) {
            self.data.insert("heat".into(), Value::Array(self.heat));
        }
        // the event records (events.rs), for the replay page's search; a record made before they existed has no "events"
        if b.log.ev.on {
            self.data.insert("events_version".into(), json!(crate::events::EVENT_VERSION));
            self.data.insert("events".into(), crate::events::events_json(b));
        }
        self.data.insert("result".into(), json!({"winner": result.winner, "turns": result.turns_taken, "causes": causes}));
        Value::Object(self.data)
    }

    fn header(&mut self, b: &Battle) {
        let mut mechs = Map::new();
        let mut teams = Map::new();
        let mut team_order: Vec<String> = Vec::new();
        for u in 0..b.units.len() {
            let m = &b.units[u];
            let side = label(b, u);
            let max: Map<String, Value> = m
                .locations
                .keys()
                .map(|loc| {
                    let get = |t: &crate::fasthash::IndexMap<String, i64>| t.get(loc).copied().unwrap_or(0);
                    (loc.clone(), json!([get(&m.max_armor), get(&m.max_rear_armor), get(&m.max_structure)]))
                })
                .collect();
            let mut entry = json!({
                    "name": format!("{} {}", m.chassis, m.model).trim(),
                    "bot": m.bot,
                    "tons": m.mass,
                    // the pilot's skills: a replay's unit cards and Status tab had only "?" to show (the owner's team cards, 2026-12-23)
                    "gunnery": m.gunnery,
                    "piloting": m.piloting,
                    "max_hp": crate::attack_resolution::total_hp(m).to_json(),
                    "locations": m.locations.keys().collect::<Vec<_>>(),
                    "max": max,
                });
            if let Some(kind) = crate::unit_card::fixed(m) {
                entry["kind"] = kind;
            }
            mechs.insert(side.clone(), entry);
            let team = m.team.clone().unwrap_or_else(|| side.clone());
            if !team_order.contains(&team) {
                team_order.push(team.clone());
            }
            teams.insert(side, json!(team));
        }
        self.data.insert("mechs".into(), Value::Object(mechs));
        self.data.insert("teams".into(), Value::Object(teams));
        self.data.insert("team_order".into(), json!(team_order));
        self.data.insert("board".into(), board(b));
    }
}

/// What Princess's heat map looks like right now (CL21): {"maps": {team: {hex label: weight}}, "reach": {unit label: hexes}}.
/// The map is the BV-weighted record of where her team's units have stood (INTEGRATION__princess_memory), recomputed by the
/// replay itself from the seed, so any step shows what her memory held at that step. "reach" is how far each standing
/// unit could move this turn (its run MP, or jump MP when larger), by straight hex distance: the Replay masks a unit's
/// share of the team map with it (terrain is ignored).
fn heat_now(b: &Battle) -> Value {
    let mut maps = Map::new();
    for (team, mem) in b.princess.teams.iter() {
        let live: Map<String, Value> = mem.heat.activity.iter().filter(|(_, w)| **w > 0).map(|(k, w)| (k.clone(), json!(w))).collect();
        if !live.is_empty() {
            maps.insert(team.clone(), Value::Object(live));
        }
    }
    let mut reach = Map::new();
    if !maps.is_empty() {
        for u in 0..b.units.len() {
            let m = &b.units[u];
            if m.hex.is_none() || m.destroyed {
                continue;
            }
            let walk = crate::mech_state::compute_walk_mp(m);
            let run = (walk as f64 * 1.5).ceil() as i64;
            reach.insert(label(b, u), json!(run.max(crate::mech_state::compute_jump_mp(m))));
        }
    }
    json!({"maps": maps, "reach": reach})
}

/// An event record for the play page's feed, with its place in the battle's event list ("x"). A declaration's item and the replay step after it
/// both carry the records written between them, so the page needs a number to play each one (an explosion) only once.
fn event_with_index(b: &Battle, e: &crate::events::Event, x: usize) -> Value {
    let mut v = crate::events::event_json(b, e);
    v["x"] = Value::from(x);
    v
}

/// SPECTATOR PLAYBACK BY DECLARATION: one attack phase slot as it is declared, for the page (`Battle::decl_feed`; not a replay step, so the
/// replay, its step numbers and the branches addressed by them are unchanged). `of` is "fire" or "phys"; `targets` the units it declared on
/// (none: it holds, or fires only at hexes, `fired`); "events" the records written while it declared (its ATTACK rolls, a HOLD_FIRE).
pub fn decl_item(b: &Battle, of: &str, unit: usize, targets: &[usize], fired: bool, ev_from: usize) -> Value {
    let list = &b.log.ev.list;
    let from = ev_from.min(list.len());
    let events: Vec<Value> = list[from..].iter().enumerate().map(|(i, e)| event_with_index(b, e, from + i)).collect();
    let phase = if of == "phys" { "Physical attacks" } else { "Ranged attacks" };
    json!({"step": {"k": "decl", "of": of, "phase": phase, "turn": b.units[unit].turn_number, "unit": label(b, unit),
        "targets": targets.iter().map(|&t| label(b, t)).collect::<Vec<String>>(), "fired": fired}, "events": events})
}

fn label(b: &Battle, u: usize) -> String {
    b.units[u].side_name.clone().unwrap_or_default()
}

/// One unit's state now (`_mech_state` of INTEGRATION__replay.py).
pub fn unit_state(b: &Battle, u: usize) -> Value {
    let m = &b.units[u];
    let ttd = b.cfg.has("FIGHT_TO_THE_DEATH") && b.cfg.b("FIGHT_TO_THE_DEATH");
    // asked of a copy: is_destroyed marks the unit it decides about (recording must change nothing)
    let destroyed = m.destroyed || crate::mech_state::is_destroyed(&mut m.clone(), ttd);
    let locs: Map<String, Value> = m
        .locations
        .iter()
        .map(|(loc, l)| (loc.clone(), json!([l.armor.to_json(), l.rear_armor.map_or(json!(0), |r| r.to_json()), l.structure.to_json(), l.destroyed])))
        .collect();
    // the critical slots destroyed so far, by index (only where there are any: the record stays small); the play page's wings and inspector
    // show them for a past step (REC layer)
    let crit_dead: Map<String, Value> = m
        .crits
        .iter()
        .filter_map(|(loc, slots)| {
            let dead: Vec<usize> = slots.iter().enumerate().filter(|(_, sl)| sl.is_name("DESTROYED")).map(|(i, _)| i).collect();
            if dead.is_empty() { None } else { Some((loc.clone(), json!(dead))) }
        })
        .collect();
    let mut out = json!({
        "hex": m.hex,
        "facing": m.facing,
        "crit_dead": crit_dead,
        "sinks": crate::mech_state::compute_heat_dissipation(m),
        // walk / run / jump MP as they stand at this step (heat and damage taken off); short, because every unit of every step carries it
        "mp": [crate::mech_state::compute_walk_mp(m), crate::mech_state::compute_running_mp(m), crate::mech_state::compute_jump_mp(m)],
        "twist": crate::arcs::current_action(m).twist,
        "prone": m.prone,
        "shutdown": m.shutdown,
        "destroyed": destroyed,
        "heat": m.current_heat,
        "hp": crate::attack_resolution::total_hp(m).to_json(),
        "pilot_hits": m.pilot_hits,
        "locs": locs,
    });
    // ARMS FLIPPED (Core p.62; the owner, 2026-12-12: "Do we have state flags on the placards (like a prone flag. Or a flipped flag.)"): only when
    // they are, so the records of every other step stay as they were
    if crate::arcs::current_action(m).flip {
        out["flip"] = json!(true);
    }
    // a unit that is no 'Mech: what only its kind has (unit_card.rs)
    if let Some(other) = crate::unit_card::state(b, u) {
        out["ut"] = other;
    }
    out
}

/// Width, height and each hex's level and terrain features (`_board`): a water hex shows its surface, a building its
/// roof ("b": 1).
/// What lies on the board right now, for the pages to draw: burning hexes, minefields (hex, clusters left) and smoke (hex, density 1 light /
/// 2 heavy). The board itself never changes in a battle (INTEGRATION__STATE), so these ride with each play question and with each replay step
/// beside the units (a step carries them as "fx", only when there is something on the board).
pub fn effects(b: &Battle) -> Value {
    let smoke: Vec<Value> = b.board.hexes.iter().filter_map(|(l, h)| h.smoke.as_ref().map(|sm| json!([l, sm.density.parse::<i64>().unwrap_or(1)]))).collect();
    let mut out = json!({
        "fires": b.fires.iter().collect::<Vec<_>>(),
        "mines": b.minefields.iter().map(|m| json!([m.hex, m.clusters])).collect::<Vec<_>>(),
        "smoke": smoke,
        // remote C3 sensors (c3rs.rs): [hex, its Master's unit id, working now, team]
        "sensors": b.chaff.sensors.iter().map(|s| json!([s.hex, s.master, b.units.get(s.master).is_some_and(|m| s.works(m.turn_number)), s.team])).collect::<Vec<_>>(),
        // iNarc Nemesis pods lying in hexes (electronics.rs `HexPod`): [hex, the side that fired it, working now, its team]
        "pods": b.chaff.hex_pods.iter().map(|p| json!([p.hex, p.owner, p.effective, p.team])).collect::<Vec<_>>(),
    });
    // CORE_BUILDINGS: the buildings that have come down: [hex, its level now, rubble or not] (the one way the board itself changes for the eye)
    if !b.buildings.down.is_empty() {
        out["down"] = json!(b.buildings.down.iter().map(|l| json!([l, b.board.hexes[l].level, b.board.hexes[l].features.has("rubble") as i64])).collect::<Vec<_>>());
    }
    out
}

pub fn board(b: &Battle) -> Value {
    let mut hexes = Map::new();
    for (label, h) in b.board.map_hexes() {
        let feats: Map<String, Value> = h
            .features
            .0
            .iter()
            .filter(|(k, _)| k.as_str() != "foliage_elev")
            .map(|(k, v)| (k.clone(), v.first().map_or(json!([]), |p| json!(p))))
            .collect();
        let mut hex = json!({"l": h.surface_level.unwrap_or(h.level), "f": feats});
        if h.building {
            hex["b"] = json!(1);
        }
        // the sides a road leaves by (the board file's `road:1:36`: bit 0 = north, clockwise), for the pictures; a road without them joins any road beside it
        if let Some(x) = h.features.get("road").and_then(|v| v.get(1)).and_then(|s| s.trim().parse::<i64>().ok()) {
            hex["x"] = json!(x);
        }
        // CORE_BUILDINGS: its Core class, levels, ground level, Threshold and Destroy Check number, and whether it is a wall
        if let Some(x) = &h.bld {
            hex["core"] = json!({"class": x.class.name(), "levels": x.levels, "ground": h.ground_level, "threshold": x.class.threshold(), "tn": x.class.destroy_tn(), "wall": x.wall});
        }
        hexes.insert(label.clone(), hex);
    }
    json!({"width": b.board.width, "height": b.board.height, "hexes": hexes})
}

// =====================================================================================================================
// THE REPLAY PAGE: INTEGRATION__replay_viewer.html with a history inside (INTEGRATION__replay.py's render / file_name)
// =====================================================================================================================

/// The viewer page, built into the program (it opens in any browser with no other file).
const VIEWER: &str = include_str!("../../../INTEGRATION__replay_viewer.html");
const DATA_PLACEHOLDER: &str = "__REPLAY_JSON__";

/// The battle's sides as the page names them: a team of one unit by its mech ("Kontio"), a force by its team name and
/// size ("Red 4 units").
fn sides(record: &Value) -> Vec<String> {
    let mechs = record["mechs"].as_object().cloned().unwrap_or_default();
    let teams: Vec<String> = match record["team_order"].as_array() {
        Some(t) if !t.is_empty() => t.iter().filter_map(|x| x.as_str().map(String::from)).collect(),
        _ => mechs.keys().cloned().collect(),
    };
    teams
        .iter()
        .map(|t| {
            let members: Vec<&String> = mechs.keys().filter(|s| record["teams"][s.as_str()].as_str().unwrap_or(s) == t).collect();
            if members.len() == 1 {
                mechs[members[0].as_str()]["name"].as_str().unwrap_or("").to_string()
            } else {
                format!("{} {} units", t, members.len())
            }
        })
        .collect()
}

/// The page's file name: "<side>_vs_<side>_battle<N>_seed<S>.html", anything but letters, digits, "_", "." and "-"
/// made "_".
pub fn file_name(record: &Value) -> String {
    let stem = format!("{}_battle{}_seed{}", sides(record).join("_vs_"), record["sim"], record["seed"].as_str().unwrap_or(""));
    let mut out = String::new();
    let mut in_bad = false;
    for c in stem.chars() {
        if c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '-' {
            out.push(c);
            in_bad = false;
        } else if !in_bad {
            out.push('_');
            in_bad = true;
        }
    }
    out + ".html"
}

/// The viewer page with this battle's history inside it.
pub fn page(record: &Value) -> String {
    // "</" would end the <script> holding the data early
    let payload = serde_json::to_string(record).unwrap().replace("</", "<\\/");
    let title = format!("{}, battle {}", sides(record).join(" vs "), record["sim"]);
    let title = title.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&#x27;");
    VIEWER.replacen("<title>Battle Replay</title>", &format!("<title>{}</title>", title), 1).replacen(DATA_PLACEHOLDER, &payload, 1)
}
