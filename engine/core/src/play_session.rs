//! A LIVE GAME WITH A PERSON IN IT (BattleROM, first playable slice, steps E2-E6 and the server's half of S1;
//! INTEGRATION__PLAYER_DECISIONS.md Section 15). Not translated from the Python.
//!
//! The battle waits for the person through a `Link`. The desktop Lab's link is `Game` (below: the battle on its own
//! thread, a Mutex and a Condvar). The browser build has no threads, so engine/wasm gives it a link whose "wait" blocks the
//! page's play worker (an Atomics wait on a shared buffer; INTEGRATION__PLAYER_DECISIONS.md Section 18): `play_blocking`
//! plays the whole battle on the caller's stack, asking through that link.
//!
//! `Game::start` plays a battle on its own thread with a `human_bots::HumanBots` whose controller (`Screen`) turns each
//! question to the person into a JSON request - the battle's units, the question's own data (hexes the unit can reach,
//! weapons with their TN, expected damage and heat, physical attacks) and the log lines since the last request - and
//! waits until `Game::answer` gives the reply. The battle has no clock: it simply does not go on until it has the answer.
//! Every other unit is played by the normal bots. The decision list the controller keeps (`HumanBots::log`) is what a
//! replay or a branch point is made from.
//!
//! Requests ("kind") and their answers:
//!   `move_order` {candidates}            -> {"unit": id}
//!   `fire_order` {candidates}            -> {"unit": id}  (which of the person's units declares fire next, Core p.56)
//!   `stand_up` {tn, prone_turns}         -> {"stand": bool} (+ "mode": "Walk"|"Run", declared before the first attempt, Core pp.44, 51; "plan": a
//!                                           movement answer after the stand; or, staying prone, "facing"). Its queries take "run": true for a declared run
//!   `boost` {systems}                    -> {"use": bool}  (MASC / supercharger this turn)
//!   `movement` {options, attacks}        -> {"hex","facing","mode"} | {"stay": true} | {"attack": {"kind","target","hex","facing"}}
//!                                           (+ "prone": true: drop to the ground when the move is done, 1 MP, p.51) | {"eject": true} (TO:AR p.164)
//!   `tag` {candidates}                   -> {"target": id|null, "aim": "mech"|"hex"}
//!   `target` {enemies, spots}            -> {"target": id|"hex:L"|null}; while it waits, the queries `preview`, `set`, and the
//!                                           spotting action `spotters` {target} and `spot` {spotter, target|null, fires} (the owner, 2026-12-03)
//!   `declaration` {weapons, breakdown}   -> {"weapons": [ids], "modes","shots","bins","charge","aim"}
//!   `physical` {kinds}                   -> {"kind": "punch"|...|null}
//!   `end_phase` {equipment, heat}        -> {"switches": {...}} (or {})
//! While a question waits the page may also send a QUERY (`Game::query`): "path" (a move's route), "set" (a weapon's mode /
//! ammunition, answered with the weapon table afresh), "switches" / "equipment" (equipment switches, any time). A request
//! answered with something illegal is asked again, with an "error" saying why.
use std::sync::Arc;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::{Condvar, Mutex};
#[cfg(not(target_arch = "wasm32"))]
use std::time::Duration;

use serde_json::{json, Value};

use crate::attack_resolution::{arc_unavailable, DeclChoice, DeclCtx};
use crate::battle::{Battle, UnitId};
use crate::dice::PcgDice;
use crate::equipment::ItemId;
use crate::equipment_systems as equip;
use crate::fasthash::HashSet;
use crate::fire_modes::Planner;
use crate::gladiator_bots::GladiatorBots;
use crate::human_bots::{Controller, HumanBots, PhysicalChoice};
use crate::mech_state as ms;
use crate::mech_state::ArcAction;
use crate::physical::PhysOption;
use crate::move_options::{self, PathNotes};
use crate::orchestrator::{play_on, start_battle_with, with_move_context, PathGate};
use crate::ranged_combat::Pick;
use crate::scenario::Scenario;
use crate::split_fire::Aim;

const BOOST_LABEL: &str = "MASC / supercharger";
const RADICAL_LABEL: &str = "radical heat sink system";

/// What the battle gets back while it waits: the person's answer, or a question about the waiting question's data.
pub enum Incoming {
    Answer(Value),
    Query(Value),
}

/// The teams of a play setup that a person plays (bot "human"), each turned into a bot team for the engine to build (the person answers in its
/// place). A human team with NO units is a person who only watches (the Lab's Watch; spectator mode, the owner 2026-12-15): it is taken out of
/// the setup, so the battle is the other teams', and still counted, so the game is played (and shown) rather than refused as having nobody in it.
pub fn take_human_teams(setup: &mut Value) -> Vec<String> {
    let mut human = Vec::new();
    if let Some(teams) = setup["teams"].as_array_mut() {
        teams.retain(|t| !(t["bot"].as_str() == Some("human") && t["units"].as_array().is_none_or(|u| u.is_empty()) && { human.push(t["name"].as_str().unwrap_or("").to_string()); true }));
        for t in teams {
            if t["bot"].as_str() == Some("human") {
                human.push(t["name"].as_str().unwrap_or("").to_string());
                t["bot"] = json!("gladiator");
            }
        }
    }
    human
}

/// How a waiting battle reaches the person (see the module comment): `post` shows a question, `wait` blocks until the page
/// answers it or asks something about it, `reply` answers such a query.
pub trait Link {
    fn post(&self, request: &Value);
    fn wait(&self) -> Incoming;
    fn reply(&self, reply: Value);
    /// Is a person on the other end now? False while a saved game is being played up to where it stopped (`ResumeLink`): the
    /// requests of that stretch go nowhere, so the log and the board are kept for the first request the person really sees.
    fn live(&self) -> bool {
        true
    }
    /// A NEW TIMELINE (P4, the owner 2026-11-19: "A timeline branch activates a new rng seed, which is recorded for that timeline"): the order
    /// list can hold `{"reseed": n}` just before a question. The battle asks for it first thing in each question; if it is there the dice
    /// start afresh from seed n. Only a list being played back has one.
    fn take_reseed(&self) -> Option<u64> {
        None
    }
    /// SPECTATOR PLAYBACK (the owner, 2026-12-15): one replay step as it happens, so the page can show the bots' moves and attacks paced, one
    /// at a time (`History::feed_item`). Sent only while a person is on the other end (`live`); a link that shows nothing drops it.
    fn feed(&self, _item: Value) {}
}

/// THE ORDER RECORD (P15 step 2 / P11 first slice; INTEGRATION__ORDER_FORMAT.md): a `Link` that wraps another and writes down
/// everything that passes through it, in order: each question posted ("post": kind, unit, seq) and each thing the person sent
/// ("answer" or "query", verbatim). A battle is (setup, seed, who is human) plus this list: the bots' own choices come out of the
/// engine again by themselves, so only the person's side is kept. Recording only reads: the battle sees the same answers.
pub struct RecordingLink {
    inner: Arc<dyn Link>,
    events: std::sync::Mutex<Vec<Value>>,
    /// the order list's declarative events (`branch`, timeline.rs): they stand first in the list this link writes
    declared: std::sync::Mutex<Vec<Value>>,
}

impl RecordingLink {
    pub fn new(inner: Arc<dyn Link>) -> RecordingLink {
        RecordingLink { inner, events: std::sync::Mutex::new(Vec::new()), declared: std::sync::Mutex::new(Vec::new()) }
    }
    /// The record so far, as the order list of a saved game (see `ORDER_FORMAT`).
    pub fn orders(&self, seed: u64, human_teams: &[String]) -> Value {
        json!({"order_format": ORDER_FORMAT, "engine": env!("CARGO_PKG_VERSION"), "seed": seed.to_string(), "human": human_teams, "events": self.declared.lock().unwrap().iter().chain(self.events.lock().unwrap().iter()).cloned().collect::<Vec<Value>>()})
    }
    /// The branch events of the list this game was resumed from: kept in the list written from now on.
    pub fn declare(&self, events: Vec<Value>) {
        *self.declared.lock().unwrap() = events;
    }
    /// How many flow events (question, answer, query, reseed) have been recorded: a replay step's "orders".
    pub fn count(&self) -> usize {
        self.events.lock().unwrap().len()
    }
}

/// The version of the order list's layout. Raise it with every change of the layout, and keep a reader for the old one.
pub const ORDER_FORMAT: u32 = 1;

impl Link for RecordingLink {
    fn post(&self, request: &Value) {
        self.events.lock().unwrap().push(json!({"post": {"kind": request["kind"], "unit": request["unit"]}}));
        self.inner.post(request);
    }
    fn wait(&self) -> Incoming {
        let got = self.inner.wait();
        let ev = match &got {
            Incoming::Answer(a) => json!({"answer": a}),
            // the page's look at the replay record so far changes nothing and is not part of the game
            // (and so is "los_from", the map's line-of-sight shade: a look at the board, asked again at every waypoint)
            Incoming::Query(q) if q["q"] == "history" || q["q"] == "los_from" || q["q"] == "phys_look" || q["q"] == "entry_look" || q["q"] == "takeover" => return got,
            Incoming::Query(q) => json!({"query": q}),
        };
        self.events.lock().unwrap().push(ev);
        got
    }
    fn reply(&self, reply: Value) {
        self.inner.reply(reply);
    }
    fn live(&self) -> bool {
        self.inner.live()
    }
    // the feed is a view of the battle, not part of the order list: passed on, never recorded
    fn feed(&self, item: Value) {
        self.inner.feed(item);
    }
    fn take_reseed(&self) -> Option<u64> {
        let seed = self.inner.take_reseed();
        if let Some(n) = seed {
            self.events.lock().unwrap().push(json!({"reseed": n.to_string()}));
        }
        seed
    }
}

/// A saved game played back: answers the battle's questions from an order list instead of from a person. If the battle asks
/// something the list did not record at that point (another kind of question or another unit: the engine or the setup is not the
/// one the game was played on) it stops with a message saying where, so a desynchronised replay is loud, never silently different.
pub struct ReplayLink {
    pub(crate) events: Vec<Value>,
    at: std::sync::Mutex<usize>,
}

impl ReplayLink {
    pub fn new(orders: &Value) -> Result<ReplayLink, String> {
        if orders["order_format"].as_u64() != Some(ORDER_FORMAT as u64) {
            return Err(format!("order format {} is not one this engine reads (it reads {})", orders["order_format"], ORDER_FORMAT));
        }
        // the declarative events (`branch`, timeline.rs) are applied by the battle itself, by step: they are not part of the question flow
        let events: Vec<Value> = orders["events"].as_array().ok_or("the order list has no events")?.iter().filter(|e| e.get("branch").is_none()).cloned().collect();
        Ok(ReplayLink { events, at: std::sync::Mutex::new(0) })
    }
}

impl Link for ReplayLink {
    fn post(&self, request: &Value) {
        let mut at = self.at.lock().unwrap();
        let want = &self.events.get(*at).map(|e| e["post"].clone()).unwrap_or(Value::Null);
        if want["kind"] != request["kind"] || want["unit"] != request["unit"] {
            panic!("the replay is out of step at event {}: the battle asks {} (unit {}), the record has {}", *at, request["kind"], request["unit"], want);
        }
        *at += 1;
    }
    fn wait(&self) -> Incoming {
        let mut at = self.at.lock().unwrap();
        let ev = self.events.get(*at).cloned().unwrap_or(Value::Null);
        *at += 1;
        if let Some(a) = ev.get("answer") {
            Incoming::Answer(a.clone())
        } else if let Some(q) = ev.get("query") {
            Incoming::Query(q.clone())
        } else {
            panic!("the replay ran out of recorded answers at event {}", *at - 1)
        }
    }
    fn reply(&self, _reply: Value) {}
    fn take_reseed(&self) -> Option<u64> {
        take_reseed_at(&self.events, &mut self.at.lock().unwrap())
    }
}

/// The reseed event at `at`, if that is what comes next in the list: consumed, and its seed returned (a number or text: seeds pass
/// JavaScript's exact-integer limit, so the list keeps them as text).
fn take_reseed_at(events: &[Value], at: &mut usize) -> Option<u64> {
    let r = events.get(*at)?.get("reseed")?;
    let seed = r.as_u64().or_else(|| r.as_str().and_then(|t| t.parse().ok()))?;
    *at += 1;
    Some(seed)
}

/// A SAVED GAME CONTINUED (P15: close the page, come back): the order list so far is played back as `ReplayLink` does, and from
/// where it ends the battle talks to the live link. A list saved while a question waited ends in that question's `post` (and
/// maybe queries about it): the queries are cut off and the `post` is NOT replayed, so that question is shown live again, with the
/// log and board the person has not seen. Wrap this in a `RecordingLink` and the new list is the old one carried on.
pub struct ResumeLink {
    events: Vec<Value>,
    at: std::sync::Mutex<usize>,
    live: Arc<dyn Link>,
}

impl ResumeLink {
    pub fn new(orders: &Value, live: Arc<dyn Link>) -> Result<ResumeLink, String> {
        let mut events = ReplayLink::new(orders)?.events;
        while events.last().is_some_and(|e| e.get("query").is_some()) {
            events.pop();
        }
        if events.last().is_some_and(|e| e.get("post").is_some()) {
            events.pop(); // the waiting question: asked live
        }
        Ok(ResumeLink { events, at: std::sync::Mutex::new(0), live })
    }
    fn replaying(&self) -> bool {
        *self.at.lock().unwrap() < self.events.len()
    }
}

impl Link for ResumeLink {
    fn post(&self, request: &Value) {
        if !self.replaying() {
            return self.live.post(request);
        }
        let mut at = self.at.lock().unwrap();
        let want = &self.events[*at]["post"];
        if want["kind"] != request["kind"] || want["unit"] != request["unit"] {
            panic!("the saved game is out of step at event {}: the battle asks {} (unit {}), the save has {}", *at, request["kind"], request["unit"], want);
        }
        *at += 1;
    }
    fn wait(&self) -> Incoming {
        if !self.replaying() {
            return self.live.wait();
        }
        let mut at = self.at.lock().unwrap();
        let ev = self.events[*at].clone();
        *at += 1;
        if let Some(a) = ev.get("answer") {
            Incoming::Answer(a.clone())
        } else if let Some(q) = ev.get("query") {
            Incoming::Query(q.clone())
        } else {
            panic!("the saved game is out of step at event {}: an answer was expected, the save has {}", *at - 1, ev)
        }
    }
    fn reply(&self, reply: Value) {
        if !self.replaying() {
            self.live.reply(reply);
        }
    }
    fn live(&self) -> bool {
        !self.replaying()
    }
    fn feed(&self, item: Value) {
        if !self.replaying() {
            self.live.feed(item);
        }
    }
    fn take_reseed(&self) -> Option<u64> {
        if !self.replaying() {
            return self.live.take_reseed();
        }
        take_reseed_at(&self.events, &mut self.at.lock().unwrap())
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
struct Slot {
    /// the question the battle is waiting on, and its number
    pending: Option<Value>,
    seq: u64,
    answer: Option<Value>,
    /// a query from the page while a question waits, and the reply
    /// Each query carries a number (code review S2), and the reply the number of the query it answers: a query that timed out
    /// is dropped if the engine has not taken it yet, and if it has, its late reply can no longer answer the next query.
    query: Option<(u64, Value)>,
    query_next: u64,
    query_taken: u64,
    query_reply: Option<(u64, Value)>,
    /// the battle's end: result, final units, log
    done: Option<Value>,
    /// the engine's own stop (a panic), as text
    failed: Option<String>,
    /// the page left the game (code review S5): the waiting battle stops and its thread ends
    closed: bool,
    /// the replay steps so far, as they happened (`Link::feed`): the page asks for those after the ones it has
    feed: Vec<Value>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Slot {
    /// A query not yet taken by the battle is refused at once ("no question is waiting"), so its sender does not wait out its time.
    fn drop_query(&mut self) {
        if let Some((n, _)) = self.query.take() {
            self.query_reply = Some((n, json!({"error": "no question is waiting"})));
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
pub struct Game {
    slot: Mutex<Slot>,
    cv: Condvar,
}

#[cfg(not(target_arch = "wasm32"))]
impl Link for Game {
    fn post(&self, request: &Value) {
        let mut s = self.slot.lock().unwrap();
        s.seq += 1;
        s.pending = Some(request.clone());
        s.answer = None;
        s.drop_query();
        self.cv.notify_all();
    }
    fn wait(&self) -> Incoming {
        let mut s = self.slot.lock().unwrap();
        s = self.cv.wait_while(s, |s| s.answer.is_none() && s.query.is_none() && !s.closed).unwrap();
        if s.closed && s.answer.is_none() {
            // the game was closed while it waited: unwind the battle's stack (caught in `start`) without the panic message
            drop(s);
            std::panic::resume_unwind(Box::new(CLOSED));
        }
        match s.answer.take() {
            Some(a) => Incoming::Answer(a),
            None => {
                let (n, q) = s.query.take().unwrap();
                s.query_taken = n;
                Incoming::Query(q)
            }
        }
    }
    fn reply(&self, reply: Value) {
        let mut s = self.slot.lock().unwrap();
        s.query_reply = Some((s.query_taken, reply));
        drop(s);
        self.cv.notify_all();
    }
    fn feed(&self, item: Value) {
        self.slot.lock().unwrap().feed.push(item);
        self.cv.notify_all();
    }
}

/// What a closed game's battle unwinds with (see `Game::close`).
#[cfg(not(target_arch = "wasm32"))]
const CLOSED: &str = "the game was closed";

#[cfg(not(target_arch = "wasm32"))]
impl Game {
    /// The page left the game (code review S5): a battle waiting on the person stops, its thread ends and its memory is freed.
    /// A battle that is still working (bots moving) stops at its next question. Closing twice does nothing.
    pub fn close(&self) {
        self.slot.lock().unwrap_or_else(|e| e.into_inner()).closed = true;
        self.cv.notify_all();
    }

    /// Start a battle on `seed`; the units of `human_teams` are the person's. Returns at once.
    pub fn start(scenario: Arc<Scenario>, seed: u64, human_teams: Vec<String>, colours: Value, resume: Option<Value>) -> Arc<Game> {
        let game = Arc::new(Game { slot: Mutex::new(Slot::default()), cv: Condvar::new() });
        let g = game.clone();
        std::thread::Builder::new()
            .name("battlerom-game".into())
            // 8 MB (code review S14; it was 64 MB with no reason written down). The browser build plays whole battles on the default
            // 1 MB wasm stack, so no path of the engine needs more; 8 MB, the usual main-thread size, leaves room to spare
            .stack_size(8 << 20)
            .spawn(move || {
                let g2 = g.clone();
                let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || play(&g2, &scenario, seed, &human_teams, &colours, resume.as_ref())));
                if let Err(e) = r {
                    if e.downcast_ref::<&str>() == Some(&CLOSED) {
                        return;
                    }
                    let msg = e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|m| m.to_string())).unwrap_or_else(|| "the engine stopped".into());
                    g.slot.lock().unwrap().failed = Some(msg);
                    g.cv.notify_all();
                }
            })
            .expect("start the game thread");
        game
    }

    /// The question now waiting (or the end, or the engine's failure), waiting up to `wait` for one.
    pub fn poll(&self, wait: Duration) -> Value {
        self.poll_feed(wait, None)
    }

    /// `poll`, and with `from` also the replay steps fed after the first `from` (spectator playback): {"feed": [...], "feed_from": from}.
    /// A new step ends the wait too, so the page can show the bots' actions while the battle goes on.
    pub fn poll_feed(&self, wait: Duration, from: Option<usize>) -> Value {
        let mut s = self.slot.lock().unwrap();
        let fresh = |s: &Slot| from.is_some_and(|f| s.feed.len() > f);
        if s.pending.is_none() && s.done.is_none() && s.failed.is_none() && !fresh(&s) {
            s = self.cv.wait_timeout_while(s, wait, |s| s.pending.is_none() && s.done.is_none() && s.failed.is_none() && !fresh(s)).unwrap().0;
        }
        let mut out = if let Some(f) = &s.failed {
            json!({"state": "failed", "error": f})
        } else if let Some(d) = &s.done {
            json!({"state": "done", "end": d})
        } else {
            match &s.pending {
                Some(p) => json!({"state": "pending", "seq": s.seq, "request": p}),
                None => json!({"state": "waiting"}),
            }
        };
        if let Some(f) = from {
            out["feed"] = json!(s.feed.get(f..).unwrap_or(&[]));
            out["feed_from"] = json!(f);
        }
        out
    }

    /// Answer question `seq`.
    pub fn answer(&self, seq: u64, answer: Value) -> Result<(), String> {
        let mut s = self.slot.lock().unwrap();
        if s.pending.is_none() || s.seq != seq {
            return Err("that question is not the one waiting".into());
        }
        s.pending = None;
        s.answer = Some(answer);
        // a query sent for this question that the battle has not taken yet never will be (it takes the answer first): it is refused now, not left
        // to time out. Its sender waited a minute, and the page's queries wait in one line, so every look-up after it (the next unit's lit hexes)
        // waited too: the stalls of check_web_declplay.py (2026-12-17), where a Commit overtook the fire screen's last preview
        s.drop_query();
        self.cv.notify_all();
        Ok(())
    }

    /// Ask the waiting question's own data something (a route, a weapon's mode) or set switches; the battle answers while it
    /// waits. {"error"} when no question is waiting.
    pub fn query(&self, q: Value, wait: Duration) -> Value {
        let mut s = self.slot.lock().unwrap();
        if s.pending.is_none() || s.query.is_some() {
            return json!({"error": "no question is waiting"});
        }
        s.query_next += 1;
        let n = s.query_next;
        s.query = Some((n, q));
        s.query_reply = None;
        self.cv.notify_all();
        let (mut s, _) = self.cv.wait_timeout_while(s, wait, |s| !s.query_reply.as_ref().is_some_and(|(r, _)| *r == n)).unwrap();
        match s.query_reply.take() {
            Some((r, reply)) if r == n => reply,
            _ => {
                // not answered in time: a query the engine has not taken yet is withdrawn, so it is never applied
                if s.query.as_ref().is_some_and(|(q, _)| *q == n) {
                    s.query = None;
                }
                json!({"error": "the engine did not answer"})
            }
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn play(game: &Arc<Game>, sc: &Scenario, seed: u64, human_teams: &[String], colours: &Value, resume: Option<&Value>) {
    let end = play_blocking(game.clone(), sc, seed, human_teams, colours, resume);
    game.slot.lock().unwrap().done = Some(end);
    game.cv.notify_all();
}

/// Play the whole battle on this stack, asking the person through `link`; returns the end (winner, turns, final units,
/// the log's last lines, how many decisions the person made, and the battle's replay page).
///
/// REPLAY OF A HUMAN GAME (the owner, 2026-11-27, step 1 of P15): the battle is recorded with `history::History` as it is played
/// (`b.events_on()` and a `mark` at every step, exactly as `Scenario::run_history` does for a bot battle). Recording only reads, so
/// the dice and every answer are the same with or without it. `colours` ({team: "#rrggbb"}) are the setup's team colours.
/// The end carries "replay" (the history record) and "replay_html" (the viewer page with it inside).
pub fn play_blocking(link: Arc<dyn Link>, sc: &Scenario, seed: u64, human_teams: &[String], colours: &Value, resume: Option<&Value>) -> Value {
    // a saved game (`resume`: its order list) is played back first, then the person takes over
    let link: Arc<dyn Link> = match resume {
        Some(orders) => match ResumeLink::new(orders, link) {
            Ok(r) => Arc::new(r),
            Err(e) => return json!({"error": e}),
        },
        None => link,
    };
    // every answer the person gives is written down (`RecordingLink`): the end carries it as "orders"
    let rec = Arc::new(RecordingLink::new(link));
    if let Some(orders) = resume {
        rec.declare(orders["events"].as_array().into_iter().flatten().filter(|e| e.get("branch").is_some()).cloned().collect());
    }
    let link: Arc<dyn Link> = rec.clone();
    let mut b = sc.battle(Box::new(PcgDice::new(seed)));
    let human: Vec<UnitId> = (0..b.units.len()).filter(|&u| b.units[u].team.as_deref().is_some_and(|t| human_teams.iter().any(|h| h == t))).collect();
    for &u in &human {
        let n = b.units[u].side_name.clone().unwrap_or_default();
        b.player.unit_mut(&n); // a unit a person controls has an entry: the stubs look there first
    }
    b.events_on();
    // each attack declaration goes to the page as it is made (spectator playback by declaration, `flush_decl`)
    b.decl_feed = Some(Vec::new());
    let history = std::rc::Rc::new(std::cell::RefCell::new(crate::history::History::new(1, seed)));
    // the branches of a resumed list (timeline.rs): who decides from which step, and the new seed; applied by the step counter
    let control = std::rc::Rc::new(std::cell::RefCell::new(crate::timeline::Control::from_orders(resume)));
    control.borrow_mut().apply_due(&mut b);
    control.borrow_mut().watch_link(link.clone());
    let mut marks = {
        let (history, control, rec) = (history.clone(), control.clone(), rec.clone());
        let mut head_sent = false;
        // each unit as the page last got it (`units_json`): a step sends only the units it changed
        let mut sent_units: Vec<Value> = Vec::new();
        move |b: &mut Battle, turn: i64, label: &str| {
            let info = b.step_info.clone();
            {
                // the declarations made since the last step come first: they were made before this step happened
                let done = history.borrow().len();
                flush_decl(b, &*rec, done);
                let mut h = history.borrow_mut();
                h.orders = rec.count();
                h.mark(b, turn, label);
                // spectator playback: the step just marked goes to the page as it happens (the first one carries the units and the board)
                if rec.live() {
                    let mut it = h.feed_item(b, !head_sent);
                    // a page that only watches gets no questions: each step brings what a question would of the board (`board_state`), except
                    // an attack's own result, which a player's page also sees only at the phase's end (the owner, 2026-12-17: the spectator's missing
                    // paths, TMM, skills and attack lines were "issues" of one problem: the watching page had none of a question's state). After the
                    // first step only the units a step changed are sent ("units" holds those; the page keeps the rest), so a long battle stays small.
                    if !matches!(it["step"]["k"].as_str(), Some("fire" | "phys")) {
                        // the units once, with the names the first time; the next step's comparison is made on the same form (the first step's
                        // units carry their slot names and weapons, which later ones leave out, so they are made again without: code review
                        // 2026-12-17: the declared fire, which a step does not carry, used to be built for every step and thrown away)
                        let all_full = units_json(b, !head_sent);
                        let all = all_full.as_array().cloned().unwrap_or_default();
                        let changed: Vec<Value> = all.iter().enumerate().filter(|(i, u)| !head_sent || sent_units.get(*i) != Some(*u)).map(|(_, u)| u.clone()).collect();
                        sent_units = if head_sent { all } else { units_json(b, false).as_array().cloned().unwrap_or_default() };
                        if !changed.is_empty() || !head_sent {
                            it["units"] = json!(changed);
                        }
                        it["effects"] = crate::history::effects(b);
                        // a battle with nobody playing in it is only watched: the bots' target hexes are no secret from a third party (the owner, 2026-12-21)
                        if b.player.units.is_empty() {
                            it["strikes"] = crate::artillery::strikes_all_json(b);
                        }
                    }
                    rec.feed(it);
                    head_sent = true;
                }
            }
            control.borrow_mut().on_mark(b, &info);
        }
    };
    let screen = Screen { link, history: Some(history.clone()), control: Some(control.clone()), sent_log: 0, first: true, plan: None, fire_plan: None, stand_plan: None, stand_walks: None, prone_facing: None, drop: None, eject: None, careful: None, boost_failed: Vec::new(), boost_rolled: None, types_changed: false };
    let mut bots = HumanBots::new(screen, human);
    bots.timeline = control.clone();
    // a person's units are placed by the person when the deployment rules place units before turn 1 (walk-on units enter during movement)
    let mut play = start_battle_with(&mut b, sc.max_turns, &mut marks, &mut |b, u, good| bots.deploy(b, u, good));
    play_on(&mut b, &mut bots, &mut play, &mut marks);
    let r = &play.result;
    b.sweep_destroyed();
    let sent_log = new_log(&b, &mut bots.ctl.sent_log);
    let decisions = bots.log.len();
    drop(bots);
    drop(marks);
    let mut record = std::rc::Rc::try_unwrap(history).ok().expect("the replay record has no other owner now").into_inner().finish(&b, r);
    record["colours"] = colours.clone();
    let replay_html = crate::history::page(&record);
    // "line": the battle as the Lab's run files keep it, so Get Results can open it in the Results tab (bug B21)
    let line = crate::results::battle_line(1, seed, r, 0.0, &Value::Null, &Value::Null);
    json!({"winner": r.winner, "turns": r.turns_taken, "destroyed": r.destroyed, "units": units_json(&b, false), "effects": crate::history::effects(&b), "log": sent_log, "decisions": decisions, "line": line, "seed": seed.to_string(), "replay": record, "replay_html": replay_html, "orders": rec.orders(seed, human_teams)})
}

/// SPECTATOR PLAYBACK BY DECLARATION: sends the page the attack declarations collected since the last call (`Battle::decl_feed`), each numbered by
/// the replay step it follows ("i": the step's number, `done` steps having been marked) and its place after it ("d": 1, 2, ...), so an online host
/// that sends a game's items again can tell them apart (lab_online.js `feedOut`). A link that shows nothing (a saved game played back) drops them.
/// Declarations stay on their own team's page until the phase's last one is made: the old secret switch, or the simultaneous attacks house rule.
pub fn declarations_secret(b: &Battle) -> bool {
    ["SECRET_DECLARATIONS", "SIMULTANEOUS_ATTACKS"].iter().any(|k| b.cfg.has(k) && b.cfg.b(k))
}

fn flush_decl(b: &mut Battle, link: &dyn Link, done: usize) {
    let Some(list) = b.decl_feed.as_mut() else { return };
    if list.is_empty() {
        return;
    }
    let items = std::mem::take(list);
    let i = done.saturating_sub(1);
    let live = link.live();
    for mut it in items {
        if b.decl_at.0 != i {
            b.decl_at = (i, 0);
        }
        b.decl_at.1 += 1;
        it["i"] = json!(i);
        it["d"] = json!(b.decl_at.1);
        // a fire declaration carries its unit's declared attacks as a question's "declared" / "hex_declared" do (`declared_json`), so a page that
        // only watches keeps the board's attack lines through the phase, long press for the numbers (the owner, 2026-12-16)
        if live && it["step"]["of"] == "fire" {
            let name = it["step"]["unit"].as_str().unwrap_or("").to_string();
            if let Some(u) = (0..b.units.len()).find(|&u| b.units[u].side_name.as_deref() == Some(name.as_str())) {
                let (units, hexes) = declared_json(b, Some(u));
                it["declared"] = units;
                it["hex_declared"] = hexes;
            }
        }
        if live {
            link.feed(it);
        }
    }
}

/// The page's look at the game so far: {"q": "history"} -> {"history": the replay record up to this question, "steps_done": n, "orders": n}. Reads only: the
/// battle, the dice and the order list are untouched (the link does not record it).
fn history_tool(h: &Option<std::rc::Rc<std::cell::RefCell<crate::history::History>>>, b: &Battle, q: &Value) -> Option<Value> {
    if q["q"] != "history" {
        return None;
    }
    let h = h.as_ref()?;
    let snap = h.borrow().snapshot(b);
    Some(json!({"history": snap}))
}

/// P32: {"q": "takeover"} -> {"takeover_at": n}: the replay step at which the teams the list names (a `branch` with `at_resume`) were handed over, or null
/// if nothing was handed over (yet). The page writes it into its copy of the list as an ordinary `after_step`, so a later save replays exactly.
fn takeover_tool(c: &Option<std::rc::Rc<std::cell::RefCell<crate::timeline::Control>>>, q: &Value) -> Option<Value> {
    if q["q"] != "takeover" {
        return None;
    }
    Some(json!({"takeover_at": c.as_ref().and_then(|c| c.borrow().took_over_at)}))
}

fn name(b: &Battle, u: UnitId) -> String {
    b.units[u].side_name.clone().unwrap_or_default()
}

/// What a push would do (p.83; it does no damage of its own), in the words of the page's Damage column. None: not a push.
fn push_effect(b: &Battle, attacker: UnitId, target: UnitId, o: &PhysOption) -> Option<String> {
    let (here, facing) = (b.units[target].hex.as_deref()?, crate::hex_geometry::compass_to_facing(&b.units[attacker].facing).ok()?);
    o.push.then(|| match crate::movement_attacks::displacement(b, target, here, facing) {
        ("off", _, _) => "off the map".to_string(),
        ("moved", Some(to), drop) if drop >= 2 => format!("to {}, {} levels down", to, drop),
        ("moved", Some(to), _) => format!("to {}", to),
        _ => "cannot move it".to_string(),
    })
}

/// Why the usual physical attack `kind` with `limbs` cannot be made at `target` (the blacked-out boxes, Section 14 J3): the first reason that
/// applies of those the book gives (Core pp.77, 81-83), else a general one. For the page only: the engine's own list of options decides.
fn physical_blocked_why(b: &Battle, attacker: UnitId, target: UnitId, kind: &str, limbs: &[&str]) -> String {
    let (a, t) = (&b.units[attacker], &b.units[target]);
    let (ah, th) = (a.hex.clone().unwrap_or_default(), t.hex.clone().unwrap_or_default());
    let same_level = b.board.hexes.get(&ah).map(|h| a.height().rides.base(h)) == b.board.hexes.get(&th).map(|h| t.height().rides.base(h));
    if limbs.iter().any(|l| a.locations.get(*l).is_none_or(|x| x.destroyed)) {
        return "the limb is gone".into();
    }
    if t.prone && same_level && kind != "kick" {
        return "a prone 'Mech at the same level can only be kicked, clubbed or hit by a death from above".into();
    }
    let fired: Vec<ItemId> = a.weapons_fired_this_turn.clone().map(|s| s.into_iter().collect()).unwrap_or_default();
    let locs = crate::attack_resolution::weapon_locations(a);
    let fired_in = |l: &str| fired.iter().any(|w| locs.get(w).is_some_and(|ls| ls.iter().any(|x| x == l)));
    match kind {
        "punch" if fired_in(limbs[0]) => return "this arm fired a weapon this turn".into(),
        "kick" if fired_in(limbs[0]) => return "this leg fired a weapon this turn".into(),
        "push" if fired_in("Left Arm") || fired_in("Right Arm") => return "an arm-mounted weapon fired this turn".into(),
        _ => {}
    }
    let (Ok(a_xy), Ok(t_xy), Ok(f)) = (crate::hex_geometry::parse_hex_label(&ah), crate::hex_geometry::parse_hex_label(&th), crate::hex_geometry::compass_to_facing(&a.facing)) else { return "not possible here".into() };
    let arc = crate::arcs::arcs_between(a_xy, t_xy)[f as usize];
    match kind {
        "punch" if arc == crate::arcs::REAR || (arc == crate::arcs::LEFT && limbs[0] == "Right Arm") || (arc == crate::arcs::RIGHT && limbs[0] == "Left Arm") =>
            "the target is not in this arm's arc: the forward arc, or its own side".into(),
        "kick" if arc != crate::arcs::FORWARD => "a kick needs the target in the forward arc".into(),
        "push" if crate::combat::direction_facing(a_xy, t_xy).ok() != Some(f) => "a push needs the target directly in front".into(),
        "push" if !same_level || t.prone => "a push needs a standing target at the same level".into(),
        _ => "not possible from here: a level difference, damaged actuators or the target's state".into(),
    }
}

/// WHAT A PAGE KNOWS OF THE BOARD: every question carries it, and so does each step fed to a page that only watches (a Spectate game, an online
/// watcher), so both pages show the same units, skills, moves, heat, weapons and attack lines (the owner, 2026-12-17). "units" (`units_json`, with the
/// critical slot names and weapons the first time), "effects" (fire, mines, smoke) and the fire declared so far this phase.
fn board_state(b: &Battle, with_names: bool) -> Vec<(&'static str, Value)> {
    let (declared, hexes) = declared_json(b, None);
    vec![("units", units_json(b, with_names)), ("effects", crate::history::effects(b)), ("declared", declared), ("hex_declared", hexes)]
}

/// The fire declared so far this phase, for the board's arrows (weapons and target numbers; never rolls or results): ([{a, t, w: [{name, tn, parts}]}],
/// [{a, hex, w}]); each weapon carries its number in named items (`decl_math`): the information box shows other units' attacks in full (the owner,
/// 2026-12-12). `only`: one unit's (a fed fire declaration).
fn declared_json(b: &Battle, only: Option<usize>) -> (Value, Value) {
    let keep = |a: usize| only.is_none_or(|u| u == a);
    let math_of = |a: usize, tgt: &crate::battle::DeclTarget, n: &str| -> Value { b.decl_math.iter().find(|m| m.0 == a && &m.1 == tgt && m.2 == n).map_or(Value::Null, |m| crate::tn_parts::json(&m.4)) };
    let units: Vec<Value> = b.fire_declared.iter().filter(|(a, _, _)| keep(*a)).map(|(a, t, ws)| json!({"a": a, "t": t, "w": ws.iter().map(|(n, tn)| json!({"name": n, "tn": tn, "parts": math_of(*a, &crate::battle::DeclTarget::Unit(*t), n)})).collect::<Vec<_>>()})).collect();
    // and the fire at hexes, with the same
    let mut hexes: Vec<Value> = Vec::new();
    let mut seen: Vec<(usize, String)> = Vec::new();
    for m in b.decl_math.iter().filter(|m| keep(m.0)) {
        if let crate::battle::DeclTarget::Hex(h) = &m.1 {
            if seen.contains(&(m.0, h.clone())) {
                continue;
            }
            seen.push((m.0, h.clone()));
            let ws: Vec<Value> = b.decl_math.iter().filter(|x| x.0 == m.0 && x.1 == m.1).map(|x| json!({"name": x.2, "tn": x.3, "parts": crate::tn_parts::json(&x.4)})).collect();
            hexes.push(json!({"a": m.0, "hex": h, "w": ws}));
        }
    }
    (json!(units), json!(hexes))
}

fn units_json(b: &Battle, with_names: bool) -> Value {
    // the network lines (c3.rs `map_links`): a unit's `c3_to` lists [other unit, "c3" | "c3i" | "nova", working] for each link to a later unit
    // each unit's state is made ONCE (code review 2026-12-17: it was made twice, here for the destroyed flags and again below, and this runs for every
    // replay step of every game with a person in it)
    let mut states: Vec<Value> = (0..b.units.len()).map(|u| crate::history::unit_state(b, u)).collect();
    let gone: Vec<bool> = states.iter().map(|s| s["destroyed"].as_bool().unwrap_or(false)).collect();
    let links = crate::c3::map_links(b, &gone);
    Value::Array(
        (0..b.units.len())
            .map(|u| {
                let m = &b.units[u];
                let mut s = std::mem::take(&mut states[u]);
                s["id"] = json!(u);
                s["name"] = json!(m.side_name);
                s["mech"] = json!(format!("{} {}", m.chassis, m.model).trim());
                s["team"] = json!(m.team);
                s["tons"] = json!(m.mass);
                if let Some(kind) = crate::unit_card::fixed(m) {
                    s["kind"] = kind;
                    if !m.tracks_heat() {
                        s["no_heat"] = json!(true);
                    }
                }
                s["walk"] = json!(ms::compute_walk_mp(m));
                s["run"] = json!(ms::compute_running_mp(m));
                s["jump"] = json!(ms::compute_jump_mp(m));
                s["max_heat"] = json!(m.max_heat);
                // the heat it sheds a turn (the overlay UI's heat display: "current (dissipation): end of the turn")
                s["sinks"] = json!(ms::compute_heat_dissipation(m));   // the TOTAL heat shed a turn: double sinks and a partial wing counted (the owner, 2026-12-03)
                // the heat its movement made this turn (running, jumping): the fire phase starts its heat count from it (the owner, 2026-11-27)
                s["move_heat"] = json!(m.movement_heat);
                // the rolls the Heat Phase would make at each heat level, with this unit's own numbers (the page's heat hazard warnings)
                s["heat_risks"] = crate::heat::heat_risks(m);
                s["other_heat"] = json!(crate::heat::active_system_heat(m));
                // its target movement modifier as it stands now (the placard shows it for a unit that has moved, Movement Phase only)
                s["tmm"] = json!(crate::attack_resolution::target_tmm(m));
                s["move_mode"] = json!(m.move_mode);
                // has it moved this turn (the map's moved mark and the title bar's count of units still to move)
                s["moved"] = json!(m.moved_this_turn);
                // the hexes of its move this turn, for the faint moved-path lines
                if let Some(r) = b.moved_route.get(&u) {
                    s["route"] = json!(r);
                }
                s["gunnery"] = json!(m.gunnery);
                s["piloting"] = json!(m.piloting);
                // the armor and structure kinds as the unit file names them ("Ferro-Fibrous(Inner Sphere)" -> "Ferro-Fibrous"; the Armor tab
                // draws its pips by them; the owner, 2026-12-09)
                let kind = |d: &Option<String>| d.as_deref().map(|t| t.split('(').next().unwrap_or(t).trim().trim_start_matches("IS ").trim_start_matches("Clan ").to_string()).filter(|t| !t.is_empty()).unwrap_or_else(|| "Standard".to_string());
                s["armor_kind"] = json!(kind(&m.armor_desc));
                s["structure_kind"] = json!(kind(&m.structure_desc));
                // critical slots: which are destroyed now (and, once, their names)
                let alive: serde_json::Map<String, Value> = m.crits.iter().map(|(loc, slots)| (loc.clone(), json!(slots.iter().map(|sl| !sl.is_name("DESTROYED")).collect::<Vec<_>>()))).collect();
                s["crit_alive"] = Value::Object(alive);
                if with_names {
                    let names: serde_json::Map<String, Value> = m.crits.keys().map(|loc| (loc.clone(), json!(ms::display_crits_loaded(m, loc)))).collect();
                    s["crit_names"] = Value::Object(names);
                    // the unit's weapons for the detail sheet's Weapons tab (read-only for an enemy): where, damage, heat, ranges
                    let locs = crate::attack_resolution::weapon_locations(m);
                    // which weapons are gone: a hit slot of THIS item (`instance_id`, so two of one weapon in one location are told apart), or
                    // every location it sits in destroyed (P38a; the page used to guess from the slot names)
                    let dead_ids = crate::equipment_systems::destroyed_ids(m);
                    let ws: Vec<Value> = m.items.iter().enumerate().filter(|(_, it)| it.category.as_deref() == Some("weapon") || (it.category.as_deref() != Some("ammo") && crate::chaff::device_kind(&it.name).is_some())).map(|(i, it)| {
                        // the ammunition loaded for this weapon, by kind: [{munition, bins, shots}] (the owner, 2026-12-03: "the alternative ammo should be
                        // shown in game on the mech's weapons list")
                        let mut kinds: Vec<(String, i64, i64)> = Vec::new();
                        for bin in crate::ammo::bins_for(m, i) {
                            let e = &m.items[bin];
                            let k = e.munition.clone().unwrap_or_else(|| "standard".to_string());
                            match kinds.iter_mut().find(|x| x.0 == k) {
                                Some(x) => { x.1 += 1; x.2 += e.shots_left.unwrap_or(0); }
                                None => kinds.push((k, 1, e.shots_left.unwrap_or(0))),
                            }
                        }
                        let ammo: Vec<Value> = kinds.iter().map(|(k, n, sh)| json!({"munition": k, "bins": n, "shots": sh})).collect();
                        // chaff pods, mine dispensers and booby traps sit on the weapons grid like weapons (the owner, 2026-12-10); a device is in its slot's location
                        let device = if it.category.as_deref() == Some("weapon") { None } else { crate::chaff::device_kind(&it.name) };
                        let dev_loc: Option<Vec<String>> = device.map(|_| m.crits.iter().filter(|(_, sl)| sl.iter().any(|s| matches!(s, crate::equipment::Slot::Item(x) if *x == i))).map(|(l, _)| l.clone()).collect());
                        let shots_left = if device == Some("mine") { Some(crate::mine_dispenser::SHOTS_PER_DISPENSER - b.chaff.spent.iter().filter(|x| **x == (u, i)).count().min(crate::mine_dispenser::SHOTS_PER_DISPENSER)) } else { None };
                        json!({"id": i, "device": device, "spent": device.is_some() && crate::chaff::spent(b, u, i), "shots_left": shots_left, "name": it.name, "loc": if device.is_some() { json!(dev_loc) } else { json!(locs.get(&i)) }, "heat": it.heat, "damage": it.damage_per_shot, "rack": it.rack_size, "rear": it.rear_mounted, "ammo": ammo,
                               "activatable": crate::equipment_systems::activated_item(m, i).filter(|x| x.1).map(|x| x.0), "off": crate::equipment_systems::item_off(m, i),
                               "want": b.player.unit(&name(b, u)).and_then(|c| c.activated.get(&equip::item_key(i))).copied(),
                               "destroyed": dead_ids.contains(&i) || locs.get(&i).is_some_and(|l| !l.is_empty() && l.iter().all(|x| m.locations.get(x).is_some_and(|v| v.destroyed))),
                               "jammed": it.jammed.unwrap_or(false),
                               "ranges": it.weapon_range.as_ref().map(|r| json!({"min": r.min, "short": r.short, "medium": r.medium, "long": r.long}))})
                    }).collect();
                    s["weapons"] = Value::Array(ws);
                    // artillery (Arrow IV, Thumper, Sniper) has no damage or range in the equipment table: its numbers are the artillery
                    // profile and the shot bands (the owner, 2026-12-03: "Arrow IV is not listing damage and range information")
                    let ids: Vec<(usize, i64)> = s["weapons"].as_array().map(|a| a.iter().enumerate().filter_map(|(k, w)| w["id"].as_i64().map(|i| (k, i))).collect()).unwrap_or_default();
                    for (k, i) in ids {
                        if let Some((dmg, splash)) = crate::weapon_profiles::artillery_numbers(b, u, i as usize) {
                            let (lo, hi) = crate::weapon_profiles::ARROW_RANGE;
                            let w = &mut s["weapons"][k];
                            w["damage"] = json!(dmg);
                            w["ranges"] = json!({"min": lo, "short": hi, "medium": hi, "long": hi});
                            w["note"] = json!(format!("artillery: {} hexes, {} to each hex beside the impact; {}+ hexes is a distant shot that lands next turn", format!("{}-{}", lo, hi), splash, crate::artillery::DISTANT_MIN));
                            if splash > 0 && b.units[u].items[i as usize].name.contains("CruiseMissile") {
                                w["ranges"] = json!({"min": crate::artillery::DISTANT_MIN - 1, "short": crate::artillery::DISTANT_REACH, "medium": crate::artillery::DISTANT_REACH, "long": crate::artillery::DISTANT_REACH});
                                w["note"] = json!(format!("cruise missile: fired at a hex {}+ away, lands next turn; {} to each hex beside the impact, less farther out", crate::artillery::DISTANT_MIN, splash));
                            }
                        }
                    }
                }
                s["equipment"] = equipment_json(b, u);
                s["c3_to"] = json!(links[u].iter().map(|(o, k, on)| json!([o, k, on])).collect::<Vec<_>>());
                // Narc / iNarc pods stuck to this unit, for the map's flags and the unit card (the owner, 2026-12-12: "Might need an icon for something
                // with a narc pod attached to it"): [kind ("homing", "ecm", "haywire", "nemesis"), working now, the side that fired it], one per pod in a
                // location still standing
                s["pods"] = json!(m.narc_pods.iter().filter(|p| m.locations.get(p.location.as_str()).is_some_and(|l| !l.destroyed)).map(|p| json!([p.kind, p.effective, p.owner])).collect::<Vec<_>>());
                // the field effects the map draws (the owner, 2026-12-10): how far this unit's working ECM and Active Probe reach, in hexes (0 = none)
                s["ecm_r"] = json!(if crate::electronics::hostile_field(m) { crate::electronics::field_radius(m) } else { 0 });
                s["probe_r"] = json!(crate::smoke::probe(m).map(|p| p.0).unwrap_or(0));
                // which attacks ECM can spoil (p.200): a launcher with a working Artemis link, a Narc launcher (the map flares the ECM wall when one is declared across a field)
                let (mut artemis, mut narc) = (false, false);
                for w in crate::attack_resolution::weapon_locations(m).keys() {
                    artemis |= crate::electronics::artemis_kind(m, *w).is_some();
                    narc |= m.items[*w].category.as_deref() != Some("ammo") && m.items[*w].name.to_uppercase().contains("NARC");
                }
                s["artemis"] = json!(artemis);
                s["narc"] = json!(narc);
                s
            })
            .collect(),
    )
}

fn new_log(b: &Battle, sent: &mut usize) -> Vec<String> {
    let lines = b.log.lines[(*sent).min(b.log.lines.len())..].to_vec();
    *sent = b.log.lines.len();
    lines
}

// ---------------------------------------------------------------------------------------------------------------------
// Equipment switches (the critical hit table's switches, as MegaMek has them): what a unit has, what is set, what changes
// ---------------------------------------------------------------------------------------------------------------------
fn escalating_tn(m: &ms::Mech, key: &str) -> i64 {
    equip::escalating_avoid_tn(m.escalating_turns.get(key).copied().unwrap_or(0) + 1)
}

/// The command console's two warriors for the Weapons tab: [{id "A" / "B", gunnery, piloting, hits, pilot: is it the pilot now}], who pilots, and the wish.
fn crew_json(m: &crate::mech_state::Mech, want: Option<String>) -> Value {
    let (sg, sp) = m.secondary_skills.unwrap_or((m.gunnery, m.piloting));
    let sec_hits = m.secondary_hits.unwrap_or(0);
    let (pilot, other) = (json!({"gunnery": m.gunnery, "piloting": m.piloting, "hits": m.pilot_hits}), json!({"gunnery": sg, "piloting": sp, "hits": sec_hits}));
    let (a, b2) = if m.console_b_pilots { (other, pilot) } else { (pilot, other) };
    let mut a = a;
    let mut b2 = b2;
    a["id"] = json!("A");
    b2["id"] = json!("B");
    a["pilot"] = json!(!m.console_b_pilots);
    b2["pilot"] = json!(m.console_b_pilots);
    json!({"warriors": [a, b2], "pilot": if m.console_b_pilots { "B" } else { "A" }, "want": want})
}

fn equipment_json(b: &Battle, u: UnitId) -> Value {
    let m = &b.units[u];
    let n = name(b, u);
    let ch = b.player.unit(&n);
    let on = |label: &str| ch.and_then(|c| c.escalating.get(label)).copied().unwrap_or(false);
    let mut ams = Vec::new();
    let mut jammed = Vec::new();
    let mut ppcs = Vec::new();
    for w in crate::damage_resolution::get_weapons(m) {
        let it = &m.items[w];
        if it.memo.is_ams == Some(true) || it.name.to_uppercase().contains("AMS") || it.name.to_uppercase().contains("ANTI-MISSILE") {
            ams.push(json!({"id": w, "name": it.name, "off": m.systems_off.contains(&crate::bot_heat_equipment::ams_key(w))}));
        }
        if it.jammed == Some(true) {
            jammed.push(json!({"id": w, "name": it.name, "unjam": ch.is_some_and(|c| c.unjam.contains(&it.name))}));
        }
        if it.capacitor.is_some() || crate::weapon_profiles::name_is_bombast(&it.name) {
            ppcs.push(json!({"id": w, "name": it.name, "bombast": it.capacitor.is_none(), "charged": it.charged == Some(true), "charge": ch.is_some_and(|c| c.charge.contains(&it.name)), "auto": ch.is_some_and(|c| c.auto_charge.contains(&it.name))}));
        }
    }
    json!({
        "masc": equip::system_live(m, "masc"), "supercharger": equip::system_live(m, "supercharger"),
        "boost": {"has": equip::system_live(m, "masc") || equip::system_live(m, "supercharger"), "on": on(BOOST_LABEL), "tn": escalating_tn(m, if equip::system_live(m, "masc") { "masc" } else { "supercharger" })},
        // mechanical jump boosters (TO:AUE p.105): which MP they give, and this turn's choice
        "jump_boosters": {"has": ms::compute_mechanical_jump_booster_mp(m) > 0, "mp": ms::compute_mechanical_jump_booster_mp(m), "jets": ms::compute_jump_mp(m), "on": m.jump_boosters_on},
        "radical": {"has": equip::has_system(m, "radical"), "live": equip::system_live(m, "radical"), "on": on(RADICAL_LABEL), "tn": escalating_tn(m, "radical")},
        // coolant pods: how many are left, each by id and location (the page's dropdown), this turn's flush and the chosen pod
        "coolant": {"pods": equip::unused_coolant_pods(m).len(),
                    "list": equip::unused_coolant_pods(m).iter().map(|p| json!({"id": p, "name": m.items[*p].name, "loc": crate::ammo::bin_location(m, *p)})).collect::<Vec<_>>(),
                    "mode": if ch.and_then(|c| c.coolant) == Some(true) { "now" } else { "hold" },
                    "pod": ch.and_then(|c| c.coolant_pod)},
        "sinks": {"working": ms::working_heat_sinks(m), "off": ch.and_then(|c| c.sinks_off).unwrap_or(m.deactivated_heat_sinks), "chosen": ch.is_some_and(|c| c.sinks_off.is_some())},
        "ams": ams, "jammed": jammed, "capacitors": ppcs, "jettison": crate::infantry::may_jettison(m),
        // the activated gear (Core p.180) a person can switch: what it is now and what they want (applied in the End Phase, or at once before the first move)
        "activated": equip::ACTIVATED.iter().filter(|(k, _, _)| equip::has_activated(m, k)).map(|(k, label, page)| json!({"kind": k, "name": label, "page": page, "on": equip::kind_on(m, k), "want": ch.and_then(|c| c.activated.get(*k)).copied()}))
            // ... and the gear and weapons that can be switched, each by its item id; "loc" says where it is mounted
            .chain((0..m.items.len()).filter_map(|i| equip::activated_item(m, i).map(|(page, weapon)| (i, page, weapon))).map(|(i, page, weapon)| {
                let key = equip::item_key(i);
                json!({"kind": key, "name": m.items[i].name, "page": page, "on": !equip::item_off(m, i), "want": ch.and_then(|c| c.activated.get(&key)).copied(), "weapon": weapon, "loc": crate::attack_resolution::weapon_locations(m).get(&i)})
            })).collect::<Vec<_>>(),
        // Nova CEWS network (the owner's paste): the unit's network now, the one wished for (from the End Phase / before the first move), and the team's Nova units
        "nova": {"has": m.items.iter().any(equip::is_nova), "net": m.c3_net, "want": ch.and_then(|c| c.nova_net.clone()),
                 "mates": (0..b.units.len()).filter(|&o| o != u && b.units[o].team == m.team && b.units[o].items.iter().any(equip::is_nova)).map(|o| {
                     let nm = b.units[o].side_name.clone().unwrap_or_default();
                     let want = b.player.unit(&nm).and_then(|c| c.nova_net.clone()).unwrap_or_else(|| b.units[o].c3_net.clone());
                     json!({"id": o, "name": nm, "net": want})
                 }).collect::<Vec<_>>()},
        // THE COMMAND CONSOLE (Core p.203; the owner, 2026-12-12: "Command console gets a spot in the weapon's tab with a dropdown letting you pick which
        // pilot. Show each pilot's skill and hits in that list"): warriors A and B with their skills and hits, who pilots now, and the wish (the swap
        // happens in the End Phase; before the first move at once)
        "crew": if ms::has_command_console(m) && !m.console_lost.unwrap_or(false) { crew_json(m, ch.and_then(|c| c.console_pilot.clone())) } else { Value::Null },
        "blue_shield": {"has": equip::has_system(m, "blue_shield"), "on": ch.and_then(|c| c.blue_shield).unwrap_or(false)},
        // EQUIPMENT MODES (the owner, 2026-12-12): standing choices for gear used in a physical attack (spikes and lances need none: a charge always uses them)
        "modes": {"club": {"can": !matches!(&m.club, Some(Some(_))) && !m.prone && !m.shutdown && crate::clubs::can_wield(m) && !crate::clubs::found_here(b, u).is_empty(), "kind": crate::clubs::found_here(b, u).first().copied(), "on": ch.and_then(|c| c.club_pick).unwrap_or(false)},
                  "vibro": {"has": crate::physical_gear::has_vibroblade(m), "on": ch.and_then(|c| c.vibro).unwrap_or(false)},
                  "shield": {"has": !crate::mech_state::mech_shields(m).is_empty(), "mode": ch.and_then(|c| c.shield_mode.clone()).unwrap_or_else(|| "choose".to_string())},
                  "charge_pause": {"has": m.proto().is_some_and(|d| d.edp && d.charging > 0), "on": ch.and_then(|c| c.charge_pause).unwrap_or(false)},
                  "sweep": {"has": m.infantry().is_some_and(|d| d.has("sweeper")), "on": ch.and_then(|c| c.sweep).unwrap_or(true)},
                  "implants": {"has": m.infantry().is_some_and(|d| d.has("suicide")), "on": ch.and_then(|c| c.implants).unwrap_or(false)},
                  "tool": {"has": crate::charge::front_tool(m).map(|t| t.0), "strike": ch.and_then(|c| c.tool_strike).unwrap_or(false)},
                  "blade": {"has": crate::physical_gear::has_retractable_blade(m), "extend": ch.and_then(|c| c.blade_extend).unwrap_or(true)}},
        // THE PROPPING ARM of a prone unit (Core p.67; a quad's leg, p.238): what it may prop on, what it props on now, and whether this turn's
        // first declaration has settled it. Null: nothing to choose
        "prop": prop_json(b, u),
        // voluntary shutdown (p.105): shut down now (by choice), the request for this End Phase ("off" / "on" / null)
        "power": {"shutdown": m.shutdown, "by_choice": ch.is_some_and(|c| c.held_off), "request": match ch.and_then(|c| c.power_request) { Some(true) => json!("off"), Some(false) => json!("on"), None => Value::Null }},
        // ejection is not built (a known shortfall); the switch is kept so the screen has a place for it
        "auto_eject": {"built": false},
    })
}

/// The propping limb's choice (`attack_resolution::prop_limbs`): each limb with the weapons that cannot fire while it holds the unit up.
fn prop_json(b: &Battle, u: UnitId) -> Value {
    let limbs = crate::attack_resolution::prop_limbs(b, u);
    if limbs.len() < 2 || b.units[u].shutdown {
        return Value::Null;
    }
    let locs = crate::attack_resolution::weapon_locations(&b.units[u]);
    let on = |l: &str| crate::damage_resolution::get_weapons(&b.units[u]).into_iter().filter(|w| locs.get(w).is_some_and(|x| x.iter().any(|y| y == l))).map(|w| json!({"id": w, "name": b.units[u].items[w].name})).collect::<Vec<_>>();
    json!({"now": crate::attack_resolution::prop_limb(b, u), "locked": prop_settled(b, u), "limbs": limbs.iter().map(|l| json!({"loc": l, "weapons": on(l)})).collect::<Vec<_>>()})
}

/// One limb a turn (p.67): once the unit has declared fire at its first target, the limb stands for the further ones.
fn prop_settled(b: &Battle, u: UnitId) -> bool {
    crate::split_fire::state_of(b, u).is_some_and(|s| !s.used.is_empty())
}

/// Apply equipment switches from the page to unit `u` (they stay until changed).
fn apply_switches(b: &mut Battle, u: UnitId, sw: &Value) {
    let n = name(b, u);
    if let Some(v) = sw.get("coolant").and_then(|v| v.as_str()) {
        // "now" = flush this turn; anything else holds (a person's pods never flush on their own, the owner 2026-12-09)
        b.player.unit_mut(&n).coolant = if v == "now" { Some(true) } else { None };
    }
    if sw.get("coolant_pod").is_some() {
        b.player.unit_mut(&n).coolant_pod = sw["coolant_pod"].as_u64().map(|p| p as usize);
    }
    if let Some(v) = sw.get("tolerance").and_then(|v| v.as_i64()) {
        b.player.unit_mut(&n).heat_tolerance = Some(v);
    }
    if let Some(v) = sw.get("radical").and_then(|v| v.as_bool()) {
        b.player.unit_mut(&n).escalating.insert(RADICAL_LABEL.to_string(), v);
    }
    if let Some(v) = sw.get("boost").and_then(|v| v.as_bool()) {
        b.player.unit_mut(&n).escalating.insert(BOOST_LABEL.to_string(), v);
    }
    if let Some(v) = sw.get("club").and_then(|v| v.as_bool()) {
        b.player.unit_mut(&n).club_pick = Some(v);
    }
    if let Some(v) = sw.get("prop").and_then(|v| v.as_str()) {
        if !prop_settled(b, u) && crate::attack_resolution::prop_limbs(b, u).iter().any(|l| l == v) {
            b.player.unit_mut(&n).prop = Some(v.to_string());
        }
    }
    if let Some(v) = sw.get("vibro").and_then(|v| v.as_bool()) {
        b.player.unit_mut(&n).vibro = Some(v);
    }
    if let Some(v) = sw.get("blade_extend").and_then(|v| v.as_bool()) {
        b.player.unit_mut(&n).blade_extend = Some(v);
    }
    if sw.get("jettison").and_then(|v| v.as_bool()) == Some(true) {
        crate::infantry::jettison(b, u);
    }
    if let Some(v) = sw.get("charge_pause").and_then(|v| v.as_bool()) {
        b.player.unit_mut(&n).charge_pause = Some(v);
    }
    if let Some(v) = sw.get("sweep").and_then(|v| v.as_bool()) {
        b.player.unit_mut(&n).sweep = Some(v);
    }
    if let Some(v) = sw.get("implants").and_then(|v| v.as_bool()) {
        b.player.unit_mut(&n).implants = Some(v);
    }
    if let Some(v) = sw.get("tool_strike").and_then(|v| v.as_bool()) {
        b.player.unit_mut(&n).tool_strike = Some(v);
    }
    if sw.get("sinks_off").is_some() {
        b.player.unit_mut(&n).sinks_off = sw["sinks_off"].as_i64();
    }
    // ACTIVATED GEAR (Core p.180): {kind: true / false}. Before the unit's first move it takes hold now (the game starts that way); later it waits
    // for the End Phase
    if let Some(m) = sw.get("activated").and_then(|v| v.as_object()) {
        for (k, v) in m {
            if let Some(on) = v.as_bool() {
                b.player.unit_mut(&n).activated.insert(k.clone(), on);
            }
        }
        if b.turn <= 1 && !b.units[u].moved_this_turn {
            equip::apply_wanted_activated(b, u, "before the game");
        }
    }
    // THE COMMAND CONSOLE'S PILOT ("A" / "B"; Core p.203): taken at once before the unit's first move, else in the End Phase (`console_swap`)
    if let Some(w) = sw.get("console_pilot").and_then(|v| v.as_str()).filter(|w| *w == "A" || *w == "B") {
        b.player.unit_mut(&n).console_pilot = Some(w.to_string());
        if b.turn <= 1 && !b.units[u].moved_this_turn && crate::mech_state::console_active(&b.units[u]) && (w == "B") != b.units[u].console_b_pilots {
            crate::mech_state::swap_warriors(&mut b.units[u]);
            b.log(format!("  {}: warrior {} takes the pilot's seat before the game (p.203).", n, w));
        }
    }
    // NOVA CEWS NETWORK: {"nova_link": other unit id} joins this unit with another of the team's Nova units; "nova_reset" clears the team's links
    let mut nova_changed = false;
    if let Some(o) = sw.get("nova_link").and_then(|v| v.as_u64()) {
        match equip::nova_connect(b, u, o as usize) {
            Ok(_) => nova_changed = true,
            Err(e) => b.log(format!("  [C3] Nova link refused: {}.", e)),
        }
    }
    if sw.get("nova_reset").and_then(|v| v.as_bool()) == Some(true) {
        let team = b.units[u].team.clone();
        equip::nova_reset(b, &team);
        nova_changed = true;
    }
    if nova_changed && b.turn <= 1 {
        let team = b.units[u].team.clone();
        for x in 0..b.units.len() {
            if b.units[x].team == team && !b.units[x].moved_this_turn {
                equip::apply_wanted_activated(b, x, "before the game");
            }
        }
    }
    if let Some(v) = sw.get("shield_mode").and_then(|v| v.as_str()) {
        b.player.unit_mut(&n).shield_mode = Some(if v == "auto" { "auto" } else { "choose" }.to_string());
    }
    if let Some(v) = sw.get("blue_shield").and_then(|v| v.as_bool()) {
        b.player.unit_mut(&n).blue_shield = Some(v);
    }
    // voluntary shutdown / restart, taking effect in this End Phase (p.105): "off" or "on"; anything else clears the request
    if let Some(v) = sw.get("power") {
        b.player.unit_mut(&n).power_request = match v.as_str() { Some("off") => Some(true), Some("on") => Some(false), _ => None };
    }
    if let Some(list) = sw.get("ams_off").and_then(|v| v.as_array()) {
        b.units[u].systems_off.retain(|k| !k.starts_with("ams:"));
        for id in list.iter().filter_map(|v| v.as_u64()) {
            b.units[u].systems_off.push(crate::bot_heat_equipment::ams_key(id as usize));
        }
    }
    if let Some(list) = sw.get("unjam").and_then(|v| v.as_array()) {
        let names: HashSet<String> = list.iter().filter_map(|v| v.as_str().map(String::from)).collect();
        b.player.unit_mut(&n).unjam = names;
    }
    if let Some(list) = sw.get("charge").and_then(|v| v.as_array()) {
        let names: HashSet<String> = list.iter().filter_map(|v| v.as_str().map(String::from)).collect();
        b.player.unit_mut(&n).charge = names;
    }
    if let Some(list) = sw.get("auto_charge").and_then(|v| v.as_array()) {
        let names: HashSet<String> = list.iter().filter_map(|v| v.as_str().map(String::from)).collect();
        b.player.unit_mut(&n).auto_charge = names;
    }
}

/// Queries every question answers: equipment switches.
fn common_tools(b: &mut Battle, q: &Value) -> Option<Value> {
    let u = q["unit"].as_u64()? as usize;
    if u >= b.units.len() || !b.player.is_player(&name(b, u)) {
        return Some(json!({"error": "not your unit"}));
    }
    match q["q"].as_str()? {
        "switches" => {
            apply_switches(b, u, &q["switches"]);
            Some(json!({"equipment": equipment_json(b, u)}))
        }
        "equipment" => Some(json!({"equipment": equipment_json(b, u)})),
        // the hexes the unit could see from a hex ("los_from", the owner 2026-12-06: the map darkens every hex outside the active unit's line of sight, and
        // while a move is planned it is worked out from the last waypoint). Core p.57: a 'Mech looks from its own height and sees a standing 'Mech's
        // height in each hex; the board decides (terrain, elevation, buildings). A hex with no line of sight is left out of the list.
        // THE HEX AS A TARGET (Core p.58, the same trace as a shot at a hex, `trace_los_to_hex`): the line ends at the hex's own level, so a hex behind a
        // higher hex is dark even where a standing 'Mech there would show over the rise (the owner, 2026-12-06: the shade and the "no line of sight to hex"
        // refusal disagreed).
        "los_from" => {
            let from = q["hex"].as_str().and_then(hex_of)?;
            let ah = crate::attack_resolution::los_height(&b.units[u]);
            // ... and a hex holding a unit that can be seen (a 'Mech's height shows over a rise) is lit too (the owner, 2026-12-06: "if there is a target that can
            // be seen in a hex, light up that hex")
            let unit_hexes: Vec<((i64, i64), crate::los::Height)> = b.units.iter().enumerate().filter(|(i, m)| *i != u && !m.destroyed).filter_map(|(_, m)| Some((m.hex.as_deref().and_then(hex_of)?, crate::attack_resolution::los_height(m)))).collect();
            let seen: Vec<String> = b
                .board
                .hexes
                .keys()
                .filter(|l| {
                    hex_of(l).is_some_and(|h| {
                        h == from
                            || crate::los::trace_los_to_hex(from, h, &b.board, ah).map(|t| t.result.los).unwrap_or(false)
                            || unit_hexes.iter().any(|(uh, th)| *uh == h && crate::los::has_los(from, h, &b.board, ah, *th).map(|r| r.los).unwrap_or(false))
                    })
                })
                .cloned()
                .collect();
            Some(json!({"los": seen}))
        }
        // THE PHYSICAL ATTACKS A UNIT COULD MAKE, at any time (P38b, the owner 2026-12-09: "own-side numbers only"): the engine's own list
        // (`physical::options_at`) against a made-up standing 'Mech of the same level in the hex in front, so the actuator damage, the
        // unit's own modifiers and the damage are the real ones, with NOTHING that belongs to a real target (its movement, its terrain, its
        // arc). "base" is the unit's own part of the to-hit number; each attack's "tn" is that plus the attack's own modifier. A look: it
        // changes nothing. (A push needs a real target and is left out.)
        "phys_look" => {
            // not on the board yet (the deployment questions): nothing to look at
            let (Some(ah), Ok(facing)) = (b.units[u].hex.clone(), crate::hex_geometry::compass_to_facing(&b.units[u].facing)) else { return Some(json!({"error": "not on the board"})) };
            let (a_xy, level) = (hex_of(&ah)?, b.board.hexes.get(&ah)?.level);
            let ahead = crate::princess_geometry::neighbor(a_xy, facing);
            let base = crate::physical::base_tn(&b.units[u], crate::combat::amm_of(&b.units[u], &b.units[u].move_mode), 0, 0, 0);
            let fired: HashSet<ItemId> = b.units[u].weapons_fired_this_turn.clone().map(|s| s.into_iter().collect()).unwrap_or_default();
            let act = crate::arcs::current_action(&b.units[u]);
            let groups = if b.units[u].prone || b.is_destroyed(u) { Default::default() } else { crate::physical::options_at(b, u, a_xy, facing, level, ahead, level, false, &fired, &act, crate::physical::Frame::Usual) };
            let attacks: Vec<Value> = groups.iter().flat_map(|(k, os)| os.iter().map(move |o| json!({"kind": k, "name": o.name, "limb": o.limb, "tn": base + o.mod_, "damage": o.damage.f(), "heat": o.heat}))).collect();
            Some(json!({"phys": {"base": base, "attacks": attacks}}))
        }
        // WHAT ENTERING A HEX COSTS THIS UNIT, and its risks (the owner, 2026-12-12; the Hex tab): from the unit's own hex if it is next to it, else from
        // the neighbour of that hex nearest the unit; the same `step_cost` the move search uses, so the two never disagree. A look: changes nothing.
        "entry_look" => {
            let (Some(ah), Some(mut target)) = (b.units[u].hex.clone(), q["hex"].as_str().map(|s| s.to_string())) else { return Some(json!({"error": "not on the board"})) };
            // CORE_BUILDINGS: a building is walked into, not onto, unless the unit is on a roof
            if b.board.hexes.get(&target).is_some_and(|h| h.bld.is_some()) && (crate::hex_geometry::is_inside_label(&ah) || crate::buildings::at(&b.board, &ah).is_none()) {
                target = crate::hex_geometry::inside_label(&target);
            }
            let (a_xy, t_xy) = (hex_of(&ah)?, hex_of(&target)?);
            let to = b.board.hexes.get(&target)?;
            let from_xy = (0..6)
                .map(|d| crate::princess_geometry::neighbor(t_xy, d))
                .filter(|n| hex_of(&crate::hex_geometry::hex_label(n.0, n.1).unwrap_or_default()).is_some() && b.board.hexes.contains_key(&crate::hex_geometry::hex_label(n.0, n.1).unwrap_or_default()))
                .min_by_key(|n| crate::los::hex_distance(*n, a_xy))
                .unwrap_or(a_xy);
            let from_label = crate::hex_geometry::hex_label(from_xy.0, from_xy.1).unwrap_or(ah.clone());
            let m = &b.units[u];
            let limit = crate::mech_state::ground_limit(m);
            let cost = crate::terrain_rules::step_cost(b.board.hexes.get(&from_label), to, limit, false);
            let mut risks: Vec<String> = Vec::new();
            let depth = crate::water::depth_at(&b.board, Some(&target));
            if depth >= 1 {
                risks.push(format!("water depth {}: a unit that jumps in rolls a PSR; depth 2+ floods a 'Mech's heat sinks and cripples movement", depth));
            }
            if b.board.hexes[&target].features.has("rubble") {
                risks.push("rubble: a PSR (+0) when a jump lands in it".to_string());
            }
            let magma = crate::hazards::psr_modifier(b, Some(&target));
            if magma != 0 {
                risks.push(format!("magma: PSR {:+} on entering", magma));
            }
            Some(json!({"entry": {"hex": target, "from": from_label, "cost": cost, "risks": risks}}))
        }
        _ => None,
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The controller that talks to the page
// ---------------------------------------------------------------------------------------------------------------------
struct Screen {
    link: Arc<dyn Link>,
    /// the replay record being made, for the page's "history" query while the game waits (REC layer)
    history: Option<std::rc::Rc<std::cell::RefCell<crate::history::History>>>,
    /// the branches of the list, for the page's "takeover" query (P32)
    control: Option<std::rc::Rc<std::cell::RefCell<crate::timeline::Control>>>,
    sent_log: usize,
    first: bool,
    /// a move the person planned while choosing the unit to move (`move_order`'s "plan"): the unit and the movement answer, used
    /// when that unit's movement question comes
    plan: Option<(UnitId, Value)>,
    /// the target a person planned while choosing which unit declares fire (`fire_order`'s answer): answers that unit's target question at once
    fire_plan: Option<(UnitId, Value)>,
    /// a move the person planned together with standing up (`stand_up`'s "plan", bug A2): used by that unit's movement question
    /// right after a successful stand; dropped if the stand fails (no movement question follows) or anything else moves first
    stand_plan: Option<(UnitId, Value)>,
    /// the unit whose stand_up answer declared a WALK (Core pp.44, 51), read once by `stands_walking`
    stand_walks: Option<UnitId>,
    /// the facing a person chose for a unit that stays prone (the stand_up answer's "facing"; p.51)
    prone_facing: Option<(UnitId, String)>,
    /// the unit whose movement answer asked to drop to the ground at the end (the answer's "prone": true; p.51)
    drop: Option<UnitId>,
    /// the unit whose stand_up answer said "careful": true (TO:AR p.22), read once by `careful_stand`
    careful: Option<UnitId>,
    /// the unit whose movement answer was to eject (TO:AR p.164)
    eject: Option<UnitId>,
    /// the MASC / supercharger rolls this person's chosen move made (`take_boost_failures`), and the unit they were made for: a move that
    /// is asked again after a failed roll offers no second try (the systems were used this turn)
    boost_failed: Vec<&'static str>,
    boost_rolled: Option<UnitId>,
    /// the movement question was answered with another height, form or passenger list: it is asked anew
    types_changed: bool,
}

/// Everything the movement question and its queries need about one unit's possible moves.
struct MoveView {
    req: Value,
    opts: Vec<move_options::Opt>,
    best: std::collections::BTreeMap<(String, String, String), (usize, i64)>,
    attacks: Vec<(Value, Pick)>,
}

/// Can this unit's person still choose to use MASC / a supercharger with this move? A standing 'Mech, a move that is not a stand-up
/// continuation, and at least one working system (a unit that already used them this move is `Screen::boost_rolled`'s business).
fn boost_possible(b: &Battle, u: UnitId, standup_mp: Option<i64>) -> bool {
    standup_mp.is_none() && !b.units[u].prone && !equip::live_boosters(&b.units[u]).is_empty()
}

/// The walking points among the MP a prone unit would have left once it stood at the next attempt (`Battle::stand_walk`). Before its first attempt
/// nothing is declared: a move that fits the walking MP is a walk, a dearer one a run, and with `run` the person declares a run whatever the
/// move costs. After a failed attempt or a fall partway through a move the mode is the one declared (Core pp.44, 51).
fn stand_points(b: &Battle, u: UnitId, run: bool) -> i64 {
    let m = &b.units[u];
    if m.mp_spent > 0 {
        return if m.move_mode == "Walk" { crate::orchestrator::prone_mp_left(m) - 2 } else { -1 };
    }
    if run { -1 } else { ms::compute_walk_mp(m) - 2 }
}

/// Run `f` with `points` as the unit's walking points after a stand (`stand_points`); what the battle holds is put back afterwards.
fn with_stand<T>(b: &mut Battle, u: UnitId, points: i64, f: impl FnOnce(&mut Battle) -> T) -> T {
    let saved = b.stand_walk.replace((u, points));
    let r = f(b);
    b.stand_walk = saved;
    r
}

/// Run `f` with the unit's working MASC / supercharger counted as ON (when `on`): the movement screen prices every hex the boosters could
/// reach, and marks the ones that need them. The unit's multiplier is put back afterwards; the real one is set by the rolls.
fn with_boosts<T>(b: &mut Battle, u: UnitId, on: bool, f: impl FnOnce(&mut Battle) -> T) -> T {
    if !on {
        return f(b);
    }
    let saved = b.units[u].run_mp_multiplier;
    b.units[u].run_mp_multiplier = equip::run_multiplier_by_boosters(equip::live_boosters(&b.units[u]).len());
    let r = f(b);
    b.units[u].run_mp_multiplier = saved;
    r
}

/// How many boosters a move of `mode` and `mp` needs: 0 for anything but a Run beyond the plain Running MP; None when even every working
/// booster falls short (such a hex is not offered by the search, so a None means a stale answer).
fn boost_needs(b: &Battle, u: UnitId, mode: &str, mp: i64) -> Option<usize> {
    if mode != "Run" {
        return Some(0);
    }
    let m = &b.units[u];
    equip::boosters_needed(&equip::run_mp_by_boosters(m), equip::live_boosters(m).len(), mp)
}

/// The systems the movement screen offers: each working one with the number its roll will need (Core p.180), and the Running MP with 0 / 1 / 2.
fn boost_json(b: &Battle, u: UnitId) -> Value {
    let m = &b.units[u];
    let systems: Vec<Value> = equip::live_boosters(m)
        .iter()
        .map(|k| json!({"kind": k, "label": if *k == "masc" { "MASC" } else { "Supercharger" }, "tn": equip::booster_tn(m, k)}))
        .collect();
    json!({"systems": systems, "run": equip::run_mp_by_boosters(m)})
}

/// The unit's possible moves now (in its movement context): the reach table, the charge / death-from-above stops, and the request that
/// shows them. Used for the unit being asked to move and, in `move_order`, for any unit that has not moved yet.
fn move_view(b: &mut Battle, mover: UnitId, standup_mp: Option<i64>, entry_edge: Option<&[String]>, boost: bool) -> MoveView {
    with_boosts(b, mover, boost, |b| move_view_at(b, mover, standup_mp, entry_edge, boost))
}

/// Which of a unit's move options is its careful entry into a building, if it has one.
fn careful_option(b: &Battle, u: UnitId, opts: &[move_options::Opt]) -> Option<usize> {
    let (x, y, f) = crate::hex_geometry::state_from_label(b.units[u].hex.as_deref()?, &b.units[u].facing).ok()?;
    let k = crate::buildings::careful_entry(b, u, (x, y), f, ms::compute_running_mp(&b.units[u]))?;
    opts.iter().position(|o| o.key() == k)
}

fn move_view_at(b: &mut Battle, mover: UnitId, standup_mp: Option<i64>, entry_edge: Option<&[String]>, boost: bool) -> MoveView {
    let mut notes = PathNotes::default();
    let mut states = move_options::movement_options(b, mover, standup_mp, entry_edge, true, &mut notes);
    // a unit may pass through a friend's hex but not end there (the bots exclude these hexes the same way)
    let occupied = move_options::occupied_hexes(b, mover, mover);
    states.retain(|st| !occupied.contains(&(st.0, st.1)));
    let opts = move_options::prepare_options(b, mover, &states);
    // the cheapest way to each (hex, facing, mode); the screen draws reach from these
    let mut best: std::collections::BTreeMap<(String, String, String), (usize, i64)> = Default::default();
    for (i, o) in opts.iter().enumerate() {
        let k = (o.label.to_string(), o.facing_compass.to_string(), o.mode.to_string());
        match best.get(&k) {
            Some((_, mp)) if *mp <= o.mp_spent => {}
            _ => {
                best.insert(k, (i, o.mp_spent));
            }
        }
    }
    let row = |i: usize| {
            let o = &opts[i];
            let k = o.key();
            let mut j = json!({"hex": &*o.label, "facing": o.facing_compass, "mode": o.mode, "mp": o.mp_spent, "hexes": o.fc, "heat": o.move_heat, "tmm": o.tmm,
                   "psrs": notes.psrs(&k).unwrap_or(0), "hazard": notes.hazard(&k).unwrap_or(0.0)});
            // a Run beyond the plain Running MP needs MASC / a supercharger (Core p.45): how many
            if boost {
                j["boost"] = json!(boost_needs(b, mover, &o.mode, o.mp_spent).unwrap_or(0));
            }
            j
    };
    let mut list: Vec<Value> = best.values().map(|(i, _)| row(*i)).collect();
    // CAREFUL ENTRY into a building (Core p.133, `buildings::careful_entry`): its own choice, "careful": true in the answer. Where a forced entry reaches
    // the same end the list holds that one; where nothing else does, the list's entry is the careful one and says so.
    let careful = if standup_mp.is_none() && entry_edge.is_none() && !b.units[mover].prone { careful_option(b, mover, &opts) } else { None };
    let careful_row = careful.map(|i| {
        let mut j = row(i);
        j["careful"] = json!(true);
        j["psrs"] = json!(0);
        for e in list.iter_mut().filter(|e| e["hex"] == j["hex"] && e["facing"] == j["facing"] && e["mode"] == j["mode"] && e["mp"] == j["mp"]) {
            *e = j.clone();
        }
        j
    });
    // charges and death from above (Core pp.78-80): the stops next to an enemy that has moved (or cannot), with the numbers
    let mut attacks: Vec<(Value, Pick)> = Vec::new();
    if entry_edge.is_none() && standup_mp.is_none() && !b.units[mover].prone {
        let mut n2 = PathNotes::default();
        let index = crate::move_attacks::MoverIndex::new(b, mover, standup_mp, &mut n2);
        for t in crate::forces::enemies_of(b, mover) {
            let moved = b.units[t].moved_this_turn;
            if b.units[t].hex.is_none() || !crate::move_attacks::can_be_attacked(b, t, moved) {
                continue;
            }
            let pose = crate::move_attacks::pose_of(b, t);
            let mut picks: Vec<Pick> = Vec::new();
            if !pose.prone {
                picks.extend(index.charge_states(b, &pose));
            }
            picks.extend(index.dfa_states(b, &pose));
            for p in picks {
                let (_, _, hit, tn, dmg, _side, _) = crate::move_attacks::values(b, mover, t, &pose, &p, &index);
                let self_dmg = if p.charge { crate::charge::attacker_damage(&b.units[t]) } else { crate::dfa::attacker_damage(&b.units[mover]) };
                let kind = if p.charge { "charge" } else { "dfa" };
                attacks.push((json!({"kind": kind, "target": t, "target_name": name(b, t), "hex": p.hex, "facing": p.facing, "mode": p.mode, "mp": p.mp_spent, "boost": if boost { boost_needs(b, mover, &p.mode, p.mp_spent).unwrap_or(0) } else { 0 }, "hexes": p.fc, "tn": tn, "hit": hit, "damage": dmg, "self_damage": self_dmg}), p));
            }
        }
    }
    let m = &b.units[mover];
    let req = json!({"kind": "movement", "unit": mover, "name": name(b, mover), "hex": m.hex, "facing": m.facing, "standup_mp": standup_mp, "standup_walk": standup_mp.map(|_| b.stand_walk_of(mover)),
                     "entry": entry_edge.is_some(), "walk": ms::compute_walk_mp(m), "run": if boost { equip::run_mp_by_boosters(m)[0] } else { ms::compute_running_mp(m) },
                     "jump": ms::compute_jump_mp(m), "options": list, "attacks": attacks.iter().map(|a| a.0.clone()).collect::<Vec<_>>()});
    let mut req = req;
    if let Some(j) = careful_row {
        req["careful"] = j;
    }
    if boost {
        req["boost"] = boost_json(b, mover);
    }
    if entry_edge.is_none() && standup_mp.is_none() {
        let types = crate::types_choice::offered(b, mover);
        if !types.is_null() {
            req["types"] = types;
        }
    }
    MoveView { req, opts, best, attacks }
}

/// WAYPOINTS (the owner, 2026-11-24: "Follow the route as drawn"; before that, 2026-11-22, the unit took its own best route to the last
/// hex): the route through `waypoints` (the cheapest way to each in turn, `drawn_route::chain`), what it costs, and everything the move can
/// end in from its last hex with the points left, each with the numbers of the route it would walk. Ground moves only. Returns
/// {"reach": [{hex, facing, mode, mp, hexes, tmm, heat, psrs, hazard}], "legs": [{hex, mp}...]}: the legs are the route drawn, and the
/// unit walks exactly it (`drawn_route::finish`, `orchestrator::walk_path`).
/// The piloting rolls a route will ask, each with the number it needs (the owner, 2026-11-28: the confirmation card "should show the TN's"): what
/// `orchestrator::walk_path` rolls, worked out without rolling. The unit's own modifiers plus the cause's (mud -1, magma +1 / +4).
pub fn route_rolls<S: AsRef<str>>(b: &Battle, mover: UnitId, steps: &[(S, (i64, i64, i64), i64)], running: bool) -> Vec<Value> {
    let m = &b.units[mover];
    let base = m.piloting + crate::piloting_rolls::preexisting_modifier(m) + crate::piloting_rolls::special_case_modifier(m);
    let mut here = m.hex.clone();
    let mut rolls: Vec<Value> = Vec::new();
    // a vehicle rolls for no terrain, but at Flank speed before it enters a hex after a turn, where it may slip (TW p.67; `vehicle_move::sideslip_roll`),
    // and an AirMech for a turn before its turn mode is done (TO:AR p.23; `airmech::turn_roll`)
    let driven = crate::convert::driven(m);
    let limit = b.ground_limit(mover);
    let boost = if m.vehicle().is_some_and(|v| v.flight.is_some_and(|f| f.boosting)) { 3 } else { 0 };
    let turn_mode = crate::airmech::flying(m).then(|| crate::airmech::turn_mode(m, steps.last().map_or(0, |s| s.2)));
    let (mut moved, mut straight, mut turned) = (limit.behind, 0, false);
    for (kind, (x, y, _), _) in steps {
        let kind = kind.as_ref();
        let label = crate::hex_geometry::hex_label(*x, *y).unwrap_or_default();
        let (causes, at): (Vec<&'static str>, String) = if kind == "turn" {
            let h = here.clone().unwrap_or_default();
            turned |= running && b.board.hexes.get(&h).is_some_and(|x| crate::vehicle_move::turn_risks(limit, x, moved));
            if let Some(short) = turn_mode.map(|t| t - straight).filter(|s| *s > 0) {
                rolls.push(json!({"hex": h, "cause": "tight turn", "tn": base + short}));
            }
            straight = 0;
            (if !driven && running && b.board.hexes.get(&h).is_some_and(|x| x.features.has("mud")) { vec!["mud"] } else { vec![] }, h)
        } else {
            if std::mem::take(&mut turned) && limit.sideslips() && kind != "backward" {
                rolls.push(json!({"hex": here.clone().unwrap_or_default(), "cause": "sideslip", "tn": base + boost}));
            }
            (moved, straight) = (moved + 1, straight + 1);
            let from_info = if kind == "enter" { None } else { here.as_deref().and_then(|h| b.board.hexes.get(h)).cloned() };
            let back = kind == "backward" || kind.ends_with("_back");
            let Some(to) = b.board.hexes.get(&label) else { continue };
            let c = if driven { vec![] } else { crate::terrain_rules::step_psr_causes(from_info.as_ref(), to, back, running) };
            let fall_at = match (&from_info, back) {
                (Some(f), true) if f.level < to.level => here.clone().unwrap_or_default(),
                _ => label.clone(),
            };
            here = Some(label.clone());
            (c, fall_at)
        };
        // forcing a way into a building (Core p.132): +1, and no fall when it fails (a superheavy's always does, p.241)
        if kind != "turn" && !ms::is_superheavy(m) && !(m.indoors && crate::hybrid_buildings::climbs(m)) && b.board.hexes.get(&label).is_some_and(|h| h.interior && !crate::buildings::is_civilian(h)) {
            rolls.push(json!({"hex": label, "cause": "forced entry", "tn": base + crate::buildings::ENTRY_PSR}));
        }
        for cause in causes {
            let tn = base + crate::terrain_rules::psr_modifier(cause) + crate::hazards::psr_modifier(b, Some(&at));
            rolls.push(json!({"hex": label, "cause": cause, "tn": tn}));
        }
    }
    rolls
}

/// A charge's stop and its last step (the owner, 2026-12-13): the facing the unit ends in, and the MP of the step from the stop hex into the target's
/// hex (not walked, but counted). Err: in words.
fn charge_tail(b: &Battle, mover: UnitId, attack: &Value) -> Result<(i64, i64), String> {
    let target = attack["target"].as_u64().map(|t| t as usize).filter(|t| *t < b.units.len()).ok_or("which target?")?;
    let (stop, t_label) = (attack["hex"].as_str().ok_or("which hex?")?, b.units[target].hex.clone().ok_or("the target is not on the map")?);
    let facing = crate::hex_geometry::compass_to_facing(attack["facing"].as_str().unwrap_or("")).map_err(|_| "which way does it face?".to_string())?;
    let cost = crate::terrain_rules::step_cost(b.board.hexes.get(stop), b.board.hexes.get(&t_label).ok_or("the target is off the board")?, crate::mech_state::ground_limit(&b.units[mover]), false).ok_or("the charge cannot enter that hex")?;
    Ok((facing, cost))
}

fn way_query(b: &Battle, mover: UnitId, q: &Value, boost: bool, entry: Option<&[String]>, standup: Option<i64>) -> Value {
    let hexes: Vec<(i64, i64)> = match q["waypoints"].as_array().map(|a| a.iter().map(|h| h.as_str().and_then(hex_geometry_parse)).collect::<Option<Vec<_>>>()) {
        Some(Some(h)) => h,
        _ => return json!({"error": "which waypoints?"}),
    };
    // Back up (the owner, 2026-11-27): which legs may back up, and whether the way on from the last waypoint may
    let (backs, back_reach) = back_flags(q);
    if hexes.is_empty() && !back_reach {
        return json!({"error": "which waypoints?"});
    }
    // A CHARGE on a drawn route (the owner, 2026-12-13): the waypoints end at the stop hex; the answer is the route, its cost with the step into the
    // target's hex, the mode and the piloting rolls of the walk.
    if let Some(at) = q.get("attack").filter(|a| a.is_object()) {
        let (facing, tail) = match charge_tail(b, mover, at) {
            Ok(x) => x,
            Err(e) => return json!({"error": e}),
        };
        let d = match crate::drawn_route::finish_charge(b, mover, &hexes, &backs, facing, tail) {
            Ok(d) => d,
            Err(e) => return json!({"error": e}),
        };
        let Some(path) = crate::drawn_route::route_path(b, mover, &d.pick) else { return json!({"error": "no route"}) };
        let legs: Vec<Value> = path.iter().map(|(_, (x, y, _), mp)| json!({"k": "forward", "hex": crate::hex_geometry::hex_label(*x, *y).unwrap_or_default(), "mp": mp})).collect();
        return json!({"legs": legs, "mp": d.pick.mp_spent, "mode": d.pick.mode, "hexes": d.pick.fc, "rolls": route_rolls(b, mover, &path, d.pick.mode == "Run"), "boost": if boost { boost_needs(b, mover, &d.pick.mode, d.pick.mp_spent).unwrap_or(0) } else { 0 }});
    }
    // A unit still off the map walks on from the cheapest edge hex that makes the route (the owner, 2026-12-10: walking on is the default,
    // and it plots a route like any other move); its entering step is the first leg and its cost counts.
    let chains: Vec<(crate::drawn_route::UnitWalk, crate::drawn_route::Chain)> = match entry {
        Some(edge) => match crate::drawn_route::entry_chains(b, mover, edge, &hexes, &backs) {
            Ok(x) => x,
            Err(e) => return json!({"error": e}),
        },
        None if standup.is_some() => match crate::drawn_route::stand_chains(b, mover, standup.unwrap_or(0), &hexes, &backs) {
            Ok(x) => x,
            Err(e) => return json!({"error": e}),
        },
        None => {
            let Some(uw) = crate::drawn_route::UnitWalk::of(b, mover) else { return json!({"error": "waypoints need a unit on the map"}) };
            match crate::drawn_route::chain_back(b, &uw, &hexes, &backs) {
                Ok(c) => vec![(uw, c)],
                Err(e) => return json!({"error": e}),
            }
        }
    };
    // the cheapest start is first; an entering unit's other starts are searched too for the options at the last waypoint
    let (uw, chain) = (&chains[0].0, &chains[0].1);
    // `rolls`: the piloting rolls of the finished route (waypoints ending at the destination, `facing`, `mode`), for the confirmation card
    if q["rolls"].as_bool() == Some(true) {
        let Ok(facing) = crate::hex_geometry::compass_to_facing(q["facing"].as_str().unwrap_or("")) else { return json!({"error": "which way does it face?"}) };
        let finished = match entry {
            Some(edge) => crate::drawn_route::finish_entry(b, mover, edge, &hexes, &backs, back_reach, facing, q["mode"].as_str().unwrap_or("")),
            None if standup.is_some() => crate::drawn_route::finish_stand(b, mover, standup.unwrap_or(0), &hexes, &backs, back_reach, facing, q["mode"].as_str().unwrap_or("")),
            None => crate::drawn_route::finish_back(b, mover, &hexes, &backs, back_reach, facing, q["mode"].as_str().unwrap_or("")),
        };
        let d = match finished {
            Ok(d) => d,
            Err(e) => return json!({"error": e}),
        };
        let Some(path) = crate::drawn_route::route_path(b, mover, &d.pick) else { return json!({"error": "no route"}) };
        // `boost`: the MASC / supercharger count the finished route needs (the confirmation lists them with their numbers)
        return json!({"rolls": route_rolls(b, mover, &path, d.pick.mode == "Run"), "boost": if boost { boost_needs(b, mover, &d.pick.mode, d.pick.mp_spent).unwrap_or(0) } else { 0 }});
    }
    // the route drawn, as the page's legs; an entering unit's first leg is the step onto its edge hex
    let legs_of = |uw: &crate::drawn_route::UnitWalk, path: &crate::drawn_route::Path| -> Vec<Value> {
        let mut legs: Vec<Value> = Vec::new();
        if uw.entered.is_some() {
            legs.push(json!({"k": "forward", "hex": crate::hex_geometry::hex_label(uw.start.0, uw.start.1).unwrap_or_default(), "mp": uw.off}));
        }
        legs.extend(path.iter().map(|(_, (x, y, _), mp)| json!({"k": "forward", "hex": crate::hex_geometry::hex_label(*x, *y).unwrap_or_default(), "mp": mp + uw.off})));
        legs
    };
    // The options of every start, merged: one entry per (hex, facing, mode), the cheapest start's (the first on a tie). An entering unit
    // has several starts that can make the route (the owner, 2026-12-21: two edge hexes reach one hill hex and differ in the final facing).
    let mut reach: Vec<Value> = Vec::new();
    let mut at: crate::fasthash::HashMap<(i64, i64, i64, &'static str), usize> = Default::default();
    let mut onward = crate::drawn_route::Onward::after(b, &chains, back_reach);
    for (uw, chain) in &chains {
        let entered = uw.entered.is_some() as i64;
        let entry_gate = uw.entry_gate(b);
        let cheaper = |(x, y, f): (i64, i64, i64), mode: &'static str, mp: i64| !at.get(&(x, y, f, mode)).is_some_and(|i| reach[*i]["mp"].as_i64().is_some_and(|m| m <= mp));
        for e in onward.ends(b, uw, chain, &cheaper) {
            let (x, y, f) = e.state;
            let run = e.mode == "Run";
            let key = (x, y, f, e.mode);
            let Some(opt) = move_options::prepare_options(b, mover, &[(x, y, f, e.walked.forward_count + entered, e.mode, e.mp)]).into_iter().next() else { continue };
            let mut o = json!({"hex": e.hex, "facing": e.facing, "mode": e.mode, "mp": e.mp, "boost": if boost { boost_needs(b, mover, &e.mode, e.mp).unwrap_or(0) } else { 0 }, "hexes": e.walked.forward_count + entered, "tmm": opt.tmm, "heat": opt.move_heat,
                        "psrs": e.walked.always_psrs + entry_gate.0 + if run { e.walked.run_psrs + entry_gate.1 } else { 0 }, "hazard": e.walked.hazard + entry_gate.2});
            // at the last waypoint each facing may arrive by its own route (bug B2: back, turn, back v a back-lateral shift): the page
            // draws the route of the facing picked there
            if (x, y) == chain.at {
                o["legs"] = Value::from(legs_of(uw, &e.path));
            }
            match at.get(&key) {
                Some(&i) => reach[i] = o,
                None => {
                    at.insert(key, reach.len());
                    reach.push(o);
                }
            }
        }
    }
    json!({"reach": reach, "legs": legs_of(uw, &chain.path)})
}

/// The Back up flags of a `way` query or an answer: `backs` (a true for each waypoint whose leg may back up) and `back_reach`.
fn back_flags(q: &Value) -> (Vec<bool>, bool) {
    (q["backs"].as_array().map(|a| a.iter().map(|v| v.as_bool().unwrap_or(false)).collect()).unwrap_or_default(), q["back_reach"].as_bool().unwrap_or(false))
}

fn hex_geometry_parse(label: &str) -> Option<(i64, i64)> {
    crate::hex_geometry::parse_hex_label(label).ok()
}

impl MoveView {
    /// The route the engine will walk to a chosen end (or to a charge / DFA stop): the "path" query's answer.
    fn route(&self, b: &mut Battle, mover: UnitId, q: &Value, standup_mp: Option<i64>, entry_edge: Option<&[String]>, boost: bool) -> Option<Value> {
        let pick = if let Some(a) = q.get("attack").filter(|a| a.is_object()) {
            // a charge's cost includes the step into the target's hex, which the route tables do not hold: the route to
            // the stop is the cheapest ordinary way to end there (a jump for death from above)
            let jump = a["kind"] == "dfa";
            self.opts.iter().filter(|o| *o.label == *a["hex"].as_str().unwrap_or("") && o.facing_compass == a["facing"].as_str().unwrap_or("") && (o.mode == "Jump") == jump).min_by_key(|o| o.mp_spent).map(|o| o.pick())
        } else {
            let k = (q["hex"].as_str().unwrap_or("").to_string(), q["facing"].as_str().unwrap_or("").to_string(), q["mode"].as_str().unwrap_or("").to_string());
            self.best.get(&k).map(|(i, _)| self.opts[*i].pick())
        }?;
        let steps = crate::ranged_combat::path_to(b, mover, &pick, standup_mp, entry_edge)?;
        let list: Vec<Value> = steps
            .iter()
            .map(|(kind, (x, y, f), mp)| json!({"k": kind, "hex": crate::hex_geometry::hex_label(*x, *y).unwrap_or_default(), "facing": crate::hex_geometry::facing_to_compass(*f).unwrap_or(""), "mp": mp}))
            .collect();
        let rolls = route_rolls(b, mover, &steps, pick.mode == "Run");
        Some(json!({"path": list, "rolls": rolls, "boost": if boost { boost_needs(b, mover, &pick.mode, pick.mp_spent).unwrap_or(0) } else { 0 }}))
    }
}

impl Screen {
    /// Send `request` (units and log added) and wait for the answer, serving the page's queries meanwhile. `check` turns an
    /// answer into the engine's choice or an error text, in which case the person is asked again.
    fn ask<T>(&mut self, b: &mut Battle, request: Value, tools: impl FnMut(&mut Battle, &Value) -> Option<Value>, check: impl FnMut(&mut Battle, &Value) -> Result<T, String>) -> T {
        self.ask_with(b, request, None, tools, check)
    }

    /// `ask` with an answer the person gave ahead of time (a move planned while choosing the unit): used if `check` accepts it,
    /// else the question is asked and says why it was not.
    fn ask_with<T>(&mut self, b: &mut Battle, mut request: Value, preset: Option<Value>, mut tools: impl FnMut(&mut Battle, &Value) -> Option<Value>, mut check: impl FnMut(&mut Battle, &Value) -> Result<T, String>) -> T {
        // a new timeline starts here: from this question on the dice come from the seed the list names (and the list keeps it, `RecordingLink`)
        if let Some(seed) = self.link.take_reseed() {
            *b.dice.borrow_mut() = Box::new(PcgDice::new(seed));
        }
        if let Some(a) = preset {
            match check(b, &a) {
                Ok(t) => return t,
                Err(e) => request["error"] = json!(format!("What you planned is no longer possible ({}). Plan it again.", e)),
            }
        }
        // what every question carries of the board (`board_state`): the units, the fire, mines and smoke, the fire declared so far
        for (k, v) in board_state(b, self.first) {
            request[k] = v;
        }
        // THE ASKED TEAM'S OWN DISTANT SHOTS IN FLIGHT, with their target hexes (the owner, 2026-12-20: "Add the markers"): the hex is secret from the other side
        // (Core p.182), so only the team of the unit being asked (or of the units to choose from) is told, in this question and no other (board_state is for every
        // page, watchers' too, and carries none)
        let asked = request["unit"].as_u64().or_else(|| request["candidates"].as_array().and_then(|c| c.first()).and_then(|c| c.as_u64().or_else(|| c["id"].as_u64())));
        if let Some(u) = asked.map(|u| u as usize).filter(|u| *u < b.units.len()) {
            let team = b.units[u].team.clone();
            request["strikes"] = crate::artillery::strikes_json(b, &team);
        }
        // THE SECRET DECLARATIONS HOUSE RULE (the owner, 2026-12-12: "Simultaneous declaration is a house rule in options"; Batch 5): the page shows each player only
        // their own team's declared attacks until the phase's declarations are complete
        if crate::play_session::declarations_secret(b) {
            request["secret"] = json!(true);
        }
        // the declarations made since the last step reach the page before the question, so it shows them in turn first (the owner, 2026-12-16: "So I fire 1.
        // It fires 1."); with secret declarations they wait for the phase's last one (the first resolved attack's step sends them)
        if !(crate::play_session::declarations_secret(b)) {
            let done = self.history.as_ref().map_or(0, |h| h.borrow().len());
            flush_decl(b, &*self.link, done);
        }
        // while a saved game is played up to where it stopped nobody sees the requests: the log and the board wait for the first live one
        if self.link.live() {
            request["log"] = json!(new_log(b, &mut self.sent_log));
            if self.first {
                request["board"] = crate::history::board(b);
                self.first = false;
            }
        }
        loop {
            self.link.post(&request);
            let answer = loop {
                match self.link.wait() {
                    Incoming::Answer(a) => break a,
                    Incoming::Query(q) => {
                        let reply = tools(b, &q).or_else(|| common_tools(b, &q)).or_else(|| history_tool(&self.history, b, &q)).or_else(|| takeover_tool(&self.control, &q)).unwrap_or_else(|| json!({"error": "unknown query"}));
                        self.link.reply(reply);
                    }
                }
            };
            match check(b, &answer) {
                Ok(t) => return t,
                Err(e) => {
                    request["error"] = json!(e);
                    request["log"] = json!([]);
                    request["units"] = units_json(b, false);
                    request.as_object_mut().unwrap().remove("board");
                }
            }
        }
    }
}

fn hex_of(label: &str) -> Option<(i64, i64)> {
    crate::hex_geometry::parse_hex_label(label).ok()
}

/// The weapon table for a declaration, priced now (after any mode / ammunition choice): rows, and the candidates the engine
/// would let fire (weapon, expected damage, heat).
/// The queries the target question (the first, or a secondary one) answers while it waits: `preview` and `set`.
/// A target named in a question or answer: a unit id, or a hex as `"hex:0507"` (or `{"hex": "0507"}` beside it).
fn aim_in(v: &Value) -> Option<Aim> {
    if let Some(t) = v.as_u64() {
        return Some(Aim::Unit(t as usize));
    }
    v.as_str().and_then(|s| s.strip_prefix("hex:")).map(|h| Aim::Hex(h.to_string()))
}

/// How the page names a target: the unit id, or `"hex:0507"`.
fn aim_out(a: &Aim) -> Value {
    match a {
        Aim::Unit(u) => json!(u),
        Aim::Hex(h) => json!(format!("hex:{}", h)),
    }
}

/// The target an answer names: `{"target": id}`, `{"target": "hex:0507"}` or `{"hex": "0507"}`; None = no target.
fn answer_aim(a: &Value) -> Option<Aim> {
    if let Some(h) = a["hex"].as_str() {
        return Some(Aim::Hex(h.to_string()));
    }
    aim_in(&a["target"])
}

fn target_query(b: &mut Battle, attacker: UnitId, enemies: &[UnitId], q: &Value, default_primary: Option<Aim>) -> Option<Value> {
    let primary = aim_in(&q["primary"]).filter(|p| match p {
        Aim::Unit(u) => enemies.contains(u),
        Aim::Hex(_) => true,
    }).or(default_primary);
    // the hexes the fire screen is looking at as targets (`"hexes": ["0507", ...]`): each gets its declaration in the preview
    let hexes: Vec<String> = q["hexes"].as_array().map(|a| a.iter().filter_map(|h| h.as_str().map(String::from)).collect()).unwrap_or_default();
    // the aimed shot the fire screen has chosen, if any ({"aimed": {"<target>": "<location>"}}): every preview and set says it again
    if matches!(q["q"].as_str(), Some("preview") | Some("set")) {
        let aimed = q["aimed"].as_object().and_then(|o| o.iter().next()).and_then(|(t, l)| Some((t.parse::<usize>().ok()?, l.as_str()?.to_string())));
        let nm = name(b, attacker);
        b.player.unit_mut(&nm).aimed = aimed;
    }
    match q["q"].as_str() {
        Some("preview") => Some(target_preview(b, attacker, enemies, &hexes, primary)),
        // a mode / ammunition / rate change made on the fire screen before the target is chosen (the settings belong to the unit)
        Some("set") => {
            let t = q["target"].as_u64().map(|t| t as usize).filter(|t| enemies.contains(t));
            apply_weapon_settings(b, attacker, t.or(enemies.first().copied()), q);
            Some(target_preview(b, attacker, enemies, &hexes, primary))
        }
        // THE SPOTTING ACTION (the owner, 2026-12-03): who of the person's units could spot a target, and setting one (spotting.rs)
        Some("spotters") => {
            let team = b.units[attacker].team.clone().unwrap_or_default();
            Some(match aim_in(&q["target"]) {
                Some(aim) => json!({"spotters": crate::spotting::spotters_json(b, &team, &aim), "spots": crate::spotting::spots_json(b, &team)}),
                None => json!({"spots": crate::spotting::spots_json(b, &team)}),
            })
        }
        Some("spot") => {
            let team = b.units[attacker].team.clone();
            let Some(spotter) = q["spotter"].as_u64().map(|u| u as usize).filter(|&u| u < b.units.len() && b.units[u].team == team) else {
                return Some(json!({"error": "which of your units spots?"}));
            };
            let fires = q["fires"].as_bool().unwrap_or(true);
            Some(match crate::spotting::set_person_spot(b, spotter, aim_in(&q["target"]), fires) {
                Ok(()) => json!({"ok": true, "spots": crate::spotting::spots_json(b, team.as_deref().unwrap_or(""))}),
                Err(e) => json!({"error": e}),
            })
        }
        _ => None,
    }
}

/// The declaration question's body for one attacker and target: the to-hit number in its parts (the weapon rows add the range band and
/// the weapon's own modifiers on top), the weapon rows, heat and the rest. The target step's preview builds the same for every enemy.
fn decl_req_json(b: &Battle, ctx: &DeclCtx, rows: Vec<Value>, attacker: UnitId, target: UnitId) -> Value {
    let u = &b.units[attacker];
    let listed = u.gunnery + ctx.amm + ctx.tmm + ctx.los_modifier + ctx.cover + ctx.heat_mod + ctx.prone_mod + ctx.stealth_mod;
    let breakdown = json!({"gunnery": u.gunnery, "attacker_movement": ctx.amm, "attacker_mode": u.move_mode, "target_movement": ctx.tmm, "line_of_sight": ctx.los_modifier, "cover": ctx.cover,
                           "heat": ctx.heat_mod, "target_prone": ctx.prone_mod, "stealth": ctx.stealth_mod, "other": ctx.sel_pre_tn - listed, "base": ctx.sel_pre_tn,
                           "secondary": ctx.secondary, "indirect": ctx.indirect, "note": ctx.cond_note});
    // the torso twists (and arm flips) the unit may declare, with the weapons each would leave unable to fire: the page's twist arrows (the owner,
    // 2026-11-27: "manual torso twist arrows on the active unit's hex"). The first is the unit as it stands.
    let mut twists: Vec<Value> = ctx
        .arc_choices
        .iter()
        .map(|(key, act)| {
            let mut un = ctx.unavailable.clone();
            un.extend(arc_unavailable(&b.units[attacker], key));
            let mut out: Vec<usize> = un.into_iter().collect();
            out.sort_unstable();
            json!({"twist": act.twist, "flip": act.flip, "out": out})
        })
        .collect();
    // the twists that change nothing for THIS target are still the person's to take (the unit's torso turns for the rest of the turn): same weapons out as
    // the action that gives the same arcs
    for (key, act) in &ctx.arc_extra {
        let mut un = ctx.unavailable.clone();
        un.extend(arc_unavailable(&b.units[attacker], key));
        let mut out: Vec<usize> = un.into_iter().collect();
        out.sort_unstable();
        twists.push(json!({"twist": act.twist, "flip": act.flip, "out": out}));
    }
    json!({"kind": "declaration", "twists": twists, "unit": attacker, "name": name(b, attacker), "target": target, "target_name": name(b, target), "distance": ctx.distance,
           "base_tn": ctx.sel_pre_tn, "breakdown": breakdown, "weapons": rows, "heat": u.current_heat, "move_heat": u.movement_heat, "other_heat": crate::heat::active_system_heat(u),
           "dissipation": ctx.dissipation, "max_heat": u.max_heat, "indirect": ctx.indirect, "secondary": ctx.secondary,
           "target_hex": b.units[target].hex, "actions": ctx.arc_choices.len(), "booby": crate::booby::box_json(b, attacker),
           // an aimed shot is open to a person at an immobile target (p.70; Section 14 I7), and the one in force
           "aimable": (ms::is_immobile(&b.units[target]) || crate::attack_resolution::has_targeting_computer(&b.units[attacker])) && !ctx.indirect, "aim_tc": !ms::is_immobile(&b.units[target]), "aimed": ctx.aim})
}

/// The target question's `preview` query (and the answer to a `set` there): everything the fire screen needs to plan a whole turn's fire
/// before any question is answered (the owner, 2026-11-22: pick weapons and targets, then Fire!). For every enemy, the declaration's body as
/// it would be asked (weapon rows with their real numbers); the arcs once. `primary`: the enemy the first weapons go at, so the others
/// are worked out as secondary targets (+1, p.64). A quiet dry run: nothing is changed or logged.
fn target_preview(b: &mut Battle, attacker: UnitId, enemies: &[UnitId], hexes: &[String], primary: Option<Aim>) -> Value {
    b.log.quiet += 1;
    let saved = b.split_fire.clone();
    if let Some(p) = &primary {
        crate::split_fire::record_aim(b, attacker, p.clone(), &[], 0);
    }
    let mut arcs = serde_json::Map::new();
    let mut targets: Vec<Value> = Vec::new();
    for &t in enemies {
        let forward = crate::split_fire::in_forward_arc(b, attacker, t);
        let refusal = if primary.is_some() && primary != Some(Aim::Unit(t)) { crate::split_fire::refusal(b, attacker, t) } else { None };
        let ready = if refusal.is_none() { crate::attack_resolution::prepare_declaration(b, attacker, t, true) } else { crate::attack_resolution::Prep::Done };
        let crate::attack_resolution::Prep::Ready(ctx) = ready else {
            targets.push(json!({"id": t, "req": Value::Null, "forward": forward, "why": refusal}));
            continue;
        };
        let mut planner = Planner::new(attacker, t, &ctx.adjust, ctx.ams_share, ctx.pod_values.clone(), Some(ctx.hex_offset));
        let (mut rows, ..) = weapon_rows(b, &ctx, &mut planner, attacker);
        for r in rows.iter_mut() {
            if let Some(o) = r.as_object_mut() {
                let (a1, a2) = (o.remove("arc"), o.remove("arc_twist"));
                arcs.entry(r["id"].to_string()).or_insert_with(|| json!({"arc": a1, "arc_twist": a2}));
            }
        }
        targets.push(json!({"id": t, "req": decl_req_json(b, &ctx, rows, attacker, t), "forward": forward, "why": Value::Null}));
    }
    // HEXES AS TARGETS (hex_attack.rs; P20): the same body for each hex the page asked about. The secondary-target test runs with the
    // primary recorded above; the hex's own declaration is worked out as `prepare` would at Fire!.
    for h in hexes {
        let aim = Aim::Hex(h.clone());
        let forward = crate::hex_attack::in_forward_arc(b, attacker, h);
        let refusal = if primary.is_some() && primary.as_ref() != Some(&aim) { crate::split_fire::refusal_aim(b, attacker, &aim) } else { None };
        let ready = match refusal {
            Some(why) => Err(why),
            None => {
                // a hex that is the primary is declared as one (no secondary +1): drop the dry primary record while it is worked out
                if primary.as_ref() == Some(&aim) {
                    b.split_fire.retain(|s| s.attacker != attacker);
                }
                let r = crate::hex_attack::prepare(b, attacker, h, true);
                if let Some(p) = &primary {
                    if b.split_fire.iter().all(|s| s.attacker != attacker) {
                        crate::split_fire::record_aim(b, attacker, p.clone(), &[], 0);
                    }
                }
                r
            }
        };
        match ready {
            Ok(ctx) => targets.push(json!({"id": format!("hex:{}", h), "hex": h, "req": crate::hex_attack::decl_json(b, &ctx), "forward": forward, "why": Value::Null})),
            Err(why) => targets.push(json!({"id": format!("hex:{}", h), "hex": h, "req": Value::Null, "forward": forward, "why": why})),
        }
    }
    // THE PERSON'S OWN UNITS (the owner, 2026-12-12: "the base to hit and range numbers for your own units should be shown"): the same base number a
    // unit of this team would need to hit each friend, with its items, so the placard can wear the to-hit and range boxes too. Numbers only: no
    // weapon rows, and no friend is ever offered as a target.
    let my_team = b.units[attacker].team.clone();
    let mut friends: Vec<Value> = Vec::new();
    // the units still standing (the list the enemies come from): never `is_destroyed`, which marks a unit and writes an event, and a preview changes nothing
    for f in crate::forces::standing(b) {
        if f == attacker || b.units[f].team != my_team || b.units[f].hex.is_none() {
            continue;
        }
        if let crate::attack_resolution::Prep::Ready(ctx) = crate::attack_resolution::prepare_declaration(b, attacker, f, true) {
            friends.push(json!({"id": f, "base_tn": ctx.sel_pre_tn, "distance": ctx.distance, "parts": crate::tn_parts::json(&ctx.parts)}));
        }
    }
    b.split_fire = saved;
    // how many of the person's units could spot each target for a friend (the page's Spot button shows only then; the owner, 2026-12-03)
    let team = b.units[attacker].team.clone().unwrap_or_default();
    for t in targets.iter_mut() {
        if let Some(aim) = aim_in(&t["id"]) {
            // only the unit firing now can press the Spot button, so only it counts (the owner, 2026-12-03: the button showed for a target this unit
            // cannot see, because another unit of the team could spot it)
            let n = crate::spotting::spotters_json(b, &team, &aim).as_array().map_or(0, |a| a.iter().filter(|x| x["unit"] == json!(attacker)).count());
            t["spotters"] = json!(n);
        }
    }
    b.log.quiet -= 1;
    json!({"targets": targets, "friends": friends, "arcs": arcs, "spots": crate::spotting::spots_json(b, &team)})
}

/// The shot's number in its named items for the weapon row (the owner, 2026-12-10, GATOR: every separate item, none that is nothing): the base
/// items, the range band and a minimum-range penalty, the weapon's own changes, the round's own. A leftover line closes it so it always adds up.
fn row_parts(b: &mut Battle, ctx: &DeclCtx, planner: &mut Planner, attacker: UnitId, w: ItemId, bracket: Option<&str>, tn: i64) -> Value {
    use crate::tn_parts as tp;
    let plan = planner.plan_for(b, w, ctx.distance, ctx.sel_pre_tn);
    // a homing missile is rolled on a flat number: nothing else counts
    if plan.as_ref().is_some_and(|(_, _, p)| p.kind == "homing") {
        return tp::json(&vec![("homing missile: flat number".to_string(), tn)]);
    }
    let mut p = ctx.parts.clone();
    let rm = plan.as_ref().and_then(|(_, _, pl)| crate::fire_modes::range_mod(b, attacker, w, pl, ctx.distance)).or_else(|| crate::weapon_selection::weapon_range_mod(b, attacker, w, ctx.distance)).unwrap_or(0);
    let band = match bracket { Some("medium") => crate::combat::RANGE_MOD_MEDIUM, Some("long") => crate::combat::RANGE_MOD_LONG, _ => crate::combat::RANGE_MOD_SHORT };
    tp::put(&mut p, match bracket { Some("medium") => "medium range", Some("long") => "long range", _ => "short range" }, band);
    tp::put(&mut p, "inside the weapon's minimum range", rm - band);
    let mut own: Vec<(String, i64)> = Vec::new();
    ctx.adjust.parts(b, w, bracket, None, &mut |l, v| own.push((l.to_string(), v)));
    p.extend(own);
    if let Some((_, _, pl)) = &plan {
        tp::put(&mut p, &format!("ammunition: {}", pl.label()), pl.tn());
    }
    tp::json(&tp::close(p, tn, "other"))
}

fn weapon_rows(b: &mut Battle, ctx: &DeclCtx, planner: &mut Planner, attacker: UnitId) -> (Vec<Value>, Vec<crate::weapon_selection::Candidate>, Vec<HashSet<usize>>) {
    planner.forget();
    // TAG is not a weapon of the Ranged Attack Phase: its attack is its own step before that phase, and designating is all it
    // does (Core p.200; bug B11, the owner 2026-11-22). The person is asked about it in the TAG question, never in the weapon list.
    // (The bots never pick it here either: it does no damage.)
    let weapons: Vec<ItemId> = crate::damage_resolution::get_weapons(&b.units[attacker]).into_iter().filter(|w| !crate::tag::is_tag(b, attacker, *w)).collect();
    let cands = crate::weapon_selection::fire_candidates(b, attacker, ctx.distance, ctx.sel_pre_tn, Some(&ctx.adjust), &ctx.unavailable, None, &weapons, Some(&mut *planner));
    // each arc action's unavailable weapons; the first is "no change" (the engine's tie order)
    let per_action: Vec<HashSet<usize>> = ctx
        .arc_choices
        .iter()
        .map(|(key, _)| {
            let mut u = ctx.unavailable.clone();
            u.extend(arc_unavailable(&b.units[attacker], key));
            u
        })
        .collect();
    let pname = name(b, attacker);
    let mut rows: Vec<Value> = Vec::new();
    for &w in &weapons {
        let (iname, iheat, jammed, cap, rear) = {
            let it = &b.units[attacker].items[w];
            (it.name.clone(), it.heat, it.jammed == Some(true), it.capacitor.is_some(), it.rear_mounted)
        };
        // a PPC with a capacitor or a bombast laser can be charged instead of fired (Core pp.185, 188)
        let cap = cap || crate::bombast::is_bombast_item(b, attacker, w);
        let laser_charged = crate::bombast::charged(b, attacker, w);
        // an Arrow IV (any round) is fired at a HEX, never at a unit (p.182; homing at a hex, p.190): its box is greyed on a unit target (the owner, 2026-12-06)
        // a weapon the target is outside the firing arc of, standing as it is and with every torso twist / arm flip the unit may declare, has no number and
        // cannot be picked (the owner, 2026-12-09: front torso lasers were offered, with numbers, against a target right behind the unit)
        let no_arc = !per_action.is_empty() && per_action.iter().all(|u| u.contains(&w));
        let cand = if crate::weapon_profiles::is_arrow(b, attacker, w) || no_arc { None } else { cands.iter().find(|c| c.w == w) };
        let bracket = crate::weapon_selection::range_bracket(b, attacker, w, ctx.distance);
        // the number the shot is rolled against: the target's base number, the range band (Core p.64: short +0, medium +2, long +4, and the
        // minimum-range penalty) and the weapon's own modifiers. The band was missing here, so the button showed the base number even at long
        // range (the owner, 2026-11-27); the resolution (`attack_resolution`, `weapon_range_mod`) always added it.
        let tn = cand.map(|_| {
            let rm = planner.plan_for(b, w, ctx.distance, ctx.sel_pre_tn).and_then(|(_, _, plan)| crate::fire_modes::range_mod(b, attacker, w, &plan, ctx.distance)).or_else(|| crate::weapon_selection::weapon_range_mod(b, attacker, w, ctx.distance)).unwrap_or(0);
            let adj = crate::fire_modes::TnAdjust::adjust(&ctx.adjust, b, w, bracket, None);
            // the chosen round's own modifier (an LB-X cluster round -1, a precision round...): without it the number did not follow a change of ammunition
            let ammo_tn = planner.plan_for(b, w, ctx.distance, ctx.sel_pre_tn).map(|(_, _, plan)| plan.tn()).unwrap_or(0);
            // a homing missile is rolled on a flat number, no target movement or terrain (p.190, `HOMING_TN`; the resolution already does): the row showed the
            // ordinary number with the target's movement in it (the owner, 2026-12-06)
            if planner.plan_for(b, w, ctx.distance, ctx.sel_pre_tn).is_some_and(|(_, _, plan)| plan.kind == "homing") {
                return crate::weapon_profiles::HOMING_TN;
            }
            (ctx.sel_pre_tn + rm + adj + ammo_tn).max(crate::weapon_selection::PRE_TN_MIN)   // no top clamp: the page shows the real number, even above 12 (the owner, 2026-12-06)
        });
        let parts = tn.map(|t| row_parts(b, ctx, planner, attacker, w, bracket, t));
        // modes: the shot options (ammunition kind / guidance) and the rates of fire
        let mut modes: Vec<Value> = Vec::new();
        let mut rates: Vec<Value> = Vec::new();
        let mut mode_now = Value::Null;
        let mut shots_now = Value::Null;
        if let Some((_, _, plan)) = planner.plan_for(b, w, ctx.distance, ctx.sel_pre_tn) {
            mode_now = json!(plan.label());
            let kinds = planner.kinds(b, w);
            if kinds.len() > 1 {
                for k in &kinds {
                    let v = planner.value(b, w, k, ctx.distance, ctx.sel_pre_tn);
                    modes.push(json!({"label": k.label(), "ev": v.map(|x| x.0), "tn": v.map(|x| x.1), "selected": k.label() == plan.label()}));
                }
            }
            let ro = crate::fire_modes::rate_options(b, attacker, w, &plan);
            if ro.len() > 1 {
                shots_now = json!(plan.shots);
                for n in ro {
                    let mut p = plan.clone();
                    p.shots = n;
                    rates.push(json!({"shots": n, "ev": planner.value(b, w, &p, ctx.distance, ctx.sel_pre_tn).map(|x| x.0), "selected": n == plan.shots}));
                }
            }
        }
        // pop-up mines: how many go up is a setting, like a rate of fire (TW p.229)
        let m = &b.units[attacker];
        if let Some(g) = m.infantry().and_then(|d| d.gun(w)).filter(|g| g.special == crate::infantry::Special::PopUp) {
            let most = crate::infantry::mines_ready(m, g);
            if most > 1 {
                let k = b.player.unit(&pname).and_then(|c| c.shots.get(&w)).copied().map_or(most, |k| k.min(most));
                shots_now = json!(k);
                rates = (1..=most).map(|n| json!({"shots": n, "selected": n == k})).collect();
            }
        }
        // ammunition bins this weapon can draw from, and which it will
        let bins_all = crate::ammo::bins_for(&b.units[attacker], w);
        let mut bins: Vec<Value> = Vec::new();
        if !bins_all.is_empty() {
            let counted: Vec<ItemId> = bins_all.iter().copied().filter(|i| b.units[attacker].items[*i].shots_left.is_some()).collect();
            let forced = b.player.unit(&pname).and_then(|c| c.bin.get(&w)).copied().filter(|i| bins_all.contains(i));
            // the bin the shot of the round now chosen comes out of (`ammo::bin_to_draw`, as `take` picks), not the first live bin of any round
            let round = planner.plan_for(b, w, ctx.distance, ctx.sel_pre_tn).map(|(_, _, p)| (p.munition().to_string(), p.kind.clone()));
            let drawn = round.as_ref().and_then(|(m, k)| crate::ammo::bin_to_draw(b, attacker, w, Some(m), if k.is_empty() { None } else { Some(k.as_str()) }))
                .or_else(|| if counted.is_empty() { None } else { forced.or_else(|| Some(crate::ammo::auto_bin(&b.units[attacker], &counted))) });
            for i in &bins_all {
                let e = &b.units[attacker].items[*i];
                bins.push(json!({"id": i, "name": ms::loaded_name(e), "loc": crate::ammo::bin_location(&b.units[attacker], *i), "munition": e.munition, "shots": e.shots_left, "selected": Some(*i) == drawn, "chosen": Some(*i) == forced}));
            }
        }
        // the hexes this weapon can bear on: as the unit stands (no twist) and with any torso twist / arm flip it may declare
        let (arc_now, arc_twist) = {
            let m = &b.units[attacker];
            let legs = crate::arcs::leg_offsets(m);
            let now = crate::arcs::current_action(m);
            let (mut a1, mut a2): (Vec<String>, Vec<String>) = (Vec::new(), Vec::new());
            for (label, _) in b.board.map_hexes() {
                let Some(h) = hex_of(label) else { continue };
                if h == ctx.a_hex {
                    continue;
                }
                let pair = crate::arcs::arcs_between(ctx.a_hex, h);
                let bears = |action: &ArcAction| {
                    let key = crate::arcs::key_for(&pair, ctx.a_facing, action, &legs);
                    !crate::arcs::unavailable(m, &[w], &ctx.w_locs, &key).contains(&w)
                };
                if bears(&now) {
                    a1.push(label.clone());
                    a2.push(label.clone());
                } else if ctx.arc_choices.iter().any(|(_, act)| bears(act)) {
                    a2.push(label.clone());
                }
            }
            (a1, a2)
        };
        let charge = cap && b.player.unit(&pname).is_some_and(|c| c.charge.contains(&iname));
        let auto = cap && b.player.unit(&pname).is_some_and(|c| c.auto_charge.contains(&iname));
        // an Arrow IV has no range table: its bands for the page's rings are the close shot's (minimum 6, near 7-17) and the distant shot beyond (the owner, 2026-12-21)
        let ranges = if crate::weapon_profiles::is_arrow(b, attacker, w) {
            let (lo, hi) = crate::weapon_profiles::ARROW_RANGE;
            Some(json!({"min": lo - 1, "short": hi, "medium": hi, "long": crate::artillery::DISTANT_REACH}))
        } else {
            b.units[attacker].items[w].weapon_range.as_ref().map(|r| json!({"min": r.min, "short": r.short, "medium": r.medium, "long": r.long}))
        };
        rows.push(json!({"id": w, "name": iname, "loc": ctx.w_locs.get(&w), "heat": cand.map(|c| c.heat).or(iheat), "ev": cand.map(|c| c.value),
                         "tn": tn, "parts": parts, "adj": tn.map(|t| t - ctx.sel_pre_tn), "range": bracket, "damage": b.units[attacker].items[w].damage_per_shot, "rack": b.units[attacker].items[w].rack_size, "in_range": cand.is_some(), "no_arc": no_arc, "jammed": jammed,
                         "needs_twist": cand.is_some() && per_action.first().is_some_and(|u| u.contains(&w)),
                         "modes": modes, "mode": mode_now, "rates": rates, "shots": shots_now, "bins": bins,
                         "chargeable": cap, "charge": charge, "auto_charge": auto, "charged": laser_charged, "rear": rear, "arc": arc_now, "arc_twist": arc_twist,
                         "ranges": ranges}));
    }
    (rows, cands, per_action)
}

/// Apply the weapon settings in a declaration query / answer (modes, shots, bins, charge, artillery aim hexes).
fn apply_weapon_settings(b: &mut Battle, attacker: UnitId, target: Option<UnitId>, a: &Value) {
    let n = name(b, attacker);
    let by_weapon = |k: &str| -> Vec<(usize, Value)> { a.get(k).and_then(|v| v.as_object()).map(|o| o.iter().filter_map(|(w, v)| w.parse::<usize>().ok().map(|w| (w, v.clone()))).collect()).unwrap_or_default() };
    for (w, v) in by_weapon("modes") {
        if let Some(l) = v.as_str() {
            b.player.unit_mut(&n).munition.insert(w, l.to_string());
            b.player.unit_mut(&n).bin.remove(&w);      // a mode picked after a bin: the mode rules (a bin pick rules the mode, see fire_modes.rs `decide`)
        }
    }
    for (w, v) in by_weapon("shots") {
        if let Some(s) = v.as_i64() {
            b.player.unit_mut(&n).shots.insert(w, s);
        }
    }
    for (w, v) in by_weapon("bins") {
        match v.as_u64() {
            Some(i) => {
                b.player.unit_mut(&n).bin.insert(w, i as usize);
            }
            None => {
                b.player.unit_mut(&n).bin.remove(&w);
            }
        }
    }
    if let Some(list) = a.get("charge").and_then(|v| v.as_array()) {
        b.player.unit_mut(&n).charge = list.iter().filter_map(|v| v.as_str().map(String::from)).collect();
    }
    if let Some(list) = a.get("auto_charge").and_then(|v| v.as_array()) {
        b.player.unit_mut(&n).auto_charge = list.iter().filter_map(|v| v.as_str().map(String::from)).collect();
    }
    // the artillery aim hexes belong to a unit target (a shot at a hex aims at the hex itself)
    let Some(target) = target else { return };
    for (w, v) in by_weapon("aim") {
        let from = crate::forces::hex_xy(b, attacker);
        let at = crate::forces::hex_xy(b, target);
        let turn = b.units[attacker].turn_number;
        b.distant_aims.retain(|x| !(x.shooter == attacker && x.weapon == w && x.target == target && x.turn == turn));
        if let Some(hex) = v.as_str().and_then(hex_of) {
            b.distant_aims.push(crate::princess_artillery::Aim { shooter: attacker, weapon: w, target, turn, from, at, aim: Some(hex) });
        }
    }
}

/// The systems a movement answer names (`"boost": ["masc", "supercharger"]`) for a move that needs `needs` of them (Core pp.45, 204: each alone
/// gives 2 x Walking MP, both 2.5 x). Naming none leaves the choice to the rules' default (the surest roll first, PLAYER_DECISIONS row 5).
/// A move that needs none uses none, whatever was named: the systems are never switched on for nothing.
fn boost_named(b: &Battle, u: UnitId, a: &Value, needs: usize) -> Result<Vec<&'static str>, String> {
    if needs == 0 {
        return Ok(Vec::new());
    }
    let m = &b.units[u];
    let live = equip::live_boosters(m);
    let mut named: Vec<&'static str> = Vec::new();
    for v in a["boost"].as_array().into_iter().flatten() {
        let k = v.as_str().ok_or("which system?")?;
        let k = live.iter().copied().find(|l| *l == k).ok_or_else(|| format!("{} is not working", k))?;
        if !named.contains(&k) {
            named.push(k);
        }
    }
    if named.is_empty() {
        let mut by_tn = live.clone();
        by_tn.sort_by_key(|k| equip::booster_tn(m, k));
        named = by_tn.into_iter().take(needs).collect();
    }
    if named.len() < needs {
        return Err(format!("this move needs {} of MASC / supercharger", if needs == 2 { "both" } else { "one" }));
    }
    if named.len() > needs {
        return Err("this move needs only one of MASC / supercharger".to_string());
    }
    named.sort_by_key(|k| live.iter().position(|l| l == k));
    Ok(named)
}

impl Screen {
    /// One asking of the movement question. `boost`: the person may use MASC / a supercharger with this move (the screen prices the hexes they
    /// reach and marks the ones that need them); `note` is shown as the question's error line (why it is asked again). Returns the move and the
    /// systems the person named for it (not rolled yet).
    #[allow(clippy::too_many_arguments)]
    fn movement_once(&mut self, b: &mut Battle, mover: UnitId, standup_mp: Option<i64>, entry_edge: Option<&[String]>, boost: bool, note: Option<String>, types_open: bool) -> (Option<Pick>, String, PathGate, Vec<&'static str>) {
        let MoveView { mut req, opts, best, attacks } = move_view(b, mover, standup_mp, entry_edge, boost);
        // nowhere to come onto the map (a boat whose edge has no water): there is nothing to ask
        if entry_edge.is_some() && opts.is_empty() {
            return (None, "no way onto the map".into(), PathGate::default(), Vec::new());
        }
        if let Some(n) = note {
            req["error"] = json!(n);
        }
        // a move planned while the unit was being chosen
        let stand_plan = self.stand_plan.take();
        let preset = match self.plan.take() {
            Some((u, p)) if u == mover => Some(p),
            // the move planned with the stand (only right after this unit stood up)
            _ => stand_plan.filter(|(u, _)| *u == mover && standup_mp.is_some()).map(|(_, p)| p),
        };
        enum Chosen {
            Stay,
            /// not a move: another height, form or passenger list (`types_choice`), after which the question is asked anew
            Types(Value),
            End(usize),
            Attack(Pick),
            /// a route drawn through waypoints: the pick (it carries the route) and its PSRs and hazard
            Drawn(Pick, i64, f64),
        }
        // "prone": true in the answer: drop to the ground when the move is done (p.51; orchestrator::drop_to_ground)
        let boost_sel: std::cell::RefCell<Vec<&'static str>> = Default::default();
        let drop = std::cell::Cell::new(false);
        // "smash": true in the answer: the forced entries of this move fail on purpose, to bring the building down (Core p.132)
        let smash = std::cell::Cell::new(false);
        let eject = std::cell::Cell::new(false);
        self.drop = None;
        self.eject = None;
        let chosen = {
            let best_ref = &best;
            let attacks_ref = &attacks;
            let opts_ref = &opts;
            let drop = &drop;
            let smash = &smash;
            let eject = &eject;
            // what the answer chooses (the move, a charge, a stay, a drawn route)
            let chosen_of = |b: &mut Battle, a: &Value| -> Result<Chosen, String> {
                    if let Some(t) = a.get("types").filter(|t| t.is_object()) {
                        return if types_open { Ok(Chosen::Types(t.clone())) } else { Err("it is too late to change that this turn".to_string()) };
                    }
                    drop.set(a["prone"].as_bool() == Some(true));
                    smash.set(a["smash"].as_bool() == Some(true));
                    // ejecting is answered instead of a move: the unit stays where it is and the MechWarrior ejects (TO:AR p.164)
                    eject.set(a["eject"].as_bool() == Some(true) && entry_edge.is_none());
                    if eject.get() {
                        return Ok(Chosen::Stay);
                    }
                    if let Some(at) = a.get("attack").filter(|x| x.is_object()) {
                        // a charge on a drawn route (the owner, 2026-12-13): the waypoints end at the stop hex, and the route is walked as drawn
                        if let Some(ways) = a["waypoints"].as_array().filter(|w| !w.is_empty()) {
                            if at["kind"] != "charge" || standup_mp.is_some() || entry_edge.is_some() {
                                return Err("waypoints are for a charge on the ground".to_string());
                            }
                            attacks_ref
                                .iter()
                                .find(|(j, _)| j["target"] == at["target"] && j["kind"] == at["kind"] && j["hex"] == at["hex"] && j["facing"] == at["facing"])
                                .ok_or_else(|| "that charge is not possible".to_string())?;
                            let hexes: Vec<(i64, i64)> = ways.iter().map(|h| h.as_str().and_then(hex_geometry_parse)).collect::<Option<Vec<_>>>().ok_or("which waypoints?")?;
                            let (facing, tail) = charge_tail(b, mover, at)?;
                            let (backs, _) = back_flags(a);
                            let d = with_boosts(b, mover, boost, |b| crate::drawn_route::finish_charge(b, mover, &hexes, &backs, facing, tail))?;
                            if at["hex"].as_str() != Some(d.pick.hex.as_str()) {
                                return Err("the charge route must end at the stop hex".to_string());
                            }
                            return Ok(Chosen::Drawn(d.pick, d.psrs, d.hazard));
                        }
                        return attacks_ref
                            .iter()
                            .find(|(j, _)| j["target"] == at["target"] && j["kind"] == at["kind"] && j["hex"] == at["hex"] && j["facing"] == at["facing"])
                            .map(|(_, p)| Chosen::Attack(p.clone()))
                            .ok_or_else(|| "that charge or death from above is not possible".to_string());
                    }
                    if a["stay"].as_bool() == Some(true) {
                        if entry_edge.is_some() {
                            return Err("the unit has not entered the map yet: choose a hex on its edge".to_string());
                        }
                        return Ok(Chosen::Stay);
                    }
                    if a["careful"].as_bool() == Some(true) {
                        let i = if standup_mp.is_none() && entry_edge.is_none() { careful_option(b, mover, opts_ref) } else { None };
                        return i.filter(|i| *opts_ref[*i].label == *a["hex"].as_str().unwrap_or("")).map(Chosen::End).ok_or_else(|| "no careful entry there".to_string());
                    }
                    // a route drawn through waypoints is walked exactly as drawn (drawn_route.rs)
                    if let Some(ways) = a["waypoints"].as_array().filter(|w| !w.is_empty() || a["back_reach"].as_bool() == Some(true)) {
                        let hexes: Vec<(i64, i64)> = ways.iter().map(|h| h.as_str().and_then(hex_geometry_parse)).collect::<Option<Vec<_>>>().ok_or("which waypoints?")?;
                        let facing = crate::hex_geometry::compass_to_facing(a["facing"].as_str().unwrap_or("")).map_err(|_| "which way does it face?".to_string())?;
                        let (backs, back_reach) = back_flags(a);
                        let d = with_boosts(b, mover, boost, |b| match entry_edge {
                            Some(edge) => crate::drawn_route::finish_entry(b, mover, edge, &hexes, &backs, back_reach, facing, a["mode"].as_str().unwrap_or("")),
                            None if standup_mp.is_some() => crate::drawn_route::finish_stand(b, mover, standup_mp.unwrap_or(0), &hexes, &backs, back_reach, facing, a["mode"].as_str().unwrap_or("")),
                            None => crate::drawn_route::finish_back(b, mover, &hexes, &backs, back_reach, facing, a["mode"].as_str().unwrap_or("")),
                        })?;
                        if a["hex"].as_str() != Some(d.pick.hex.as_str()) {
                            return Err("the move must end at the last waypoint".to_string());
                        }
                        return Ok(Chosen::Drawn(d.pick, d.psrs, d.hazard));
                    }
                    let k = (a["hex"].as_str().unwrap_or("").to_string(), a["facing"].as_str().unwrap_or("").to_string(), a["mode"].as_str().unwrap_or("").to_string());
                    best_ref.get(&k).map(|(i, _)| Chosen::End(*i)).ok_or_else(|| format!("{} {} ({}) is not a legal end of move", k.0, k.1, k.2))
            };
            // the MASC / supercharger the answer names for it: the number the move needs (Core p.45), validated here so a bad answer asks again
            let boost_sel = &boost_sel;
            let view = MoveView { req: Value::Null, opts: opts.clone(), best: best.clone(), attacks: Vec::new() };
            self.ask_with(
                b,
                req,
                preset,
                |b, q| {
                    if q["q"].as_str() == Some("way") {
                        return Some(with_boosts(b, mover, boost, |b| way_query(b, mover, q, boost, entry_edge, standup_mp)));
                    }
                    if q["q"].as_str() != Some("path") {
                        return None;
                    }
                    with_boosts(b, mover, boost, |b| view.route(b, mover, q, standup_mp, entry_edge, boost))
                },
                |b, a| {
                    let mut c = chosen_of(b, a)?;
                    if types_open && crate::types_choice::concerns(b, mover) {
                        c = match c {
                            // going up or down on the spot is a move of its own, without a step
                            Chosen::Stay if crate::types_choice::climb(b, mover) > 0 => {
                                let (hex, facing) = (b.units[mover].hex.clone().unwrap_or_default(), b.units[mover].facing.clone());
                                let here = |mode: &str| best_ref.get(&(hex.clone(), facing.clone(), mode.to_string())).map(|x| x.0);
                                Chosen::End(here("Walk").or_else(|| here("Run")).ok_or("it has no MP for that")?)
                            }
                            c => c,
                        };
                        let floor = a["floor"].as_i64();
                        if floor != crate::types_choice::floor(b, mover) || floor.is_some() || crate::types_choice::lands(b, mover) {
                            let (hex, mode, mp) = match &c {
                                Chosen::End(i) => (opts_ref[*i].label.to_string(), opts_ref[*i].mode.to_string(), opts_ref[*i].mp_spent),
                                Chosen::Drawn(p, _, _) | Chosen::Attack(p) => (p.hex.clone(), p.mode.clone(), p.mp_spent),
                                _ => (b.units[mover].hex.clone().unwrap_or_default(), "Walk".to_string(), 0),
                            };
                            crate::types_choice::set_floor(b, mover, floor, &hex, &mode, mp)?;
                            if crate::types_choice::lands(b, mover) {
                                crate::types_choice::landing(b, mover, &hex, &mode, mp)?;
                            }
                        }
                    }
                    let needs = if boost {
                        match &c {
                            Chosen::End(i) => boost_needs(b, mover, &opts_ref[*i].mode, opts_ref[*i].mp_spent),
                            Chosen::Drawn(p, _, _) | Chosen::Attack(p) => boost_needs(b, mover, &p.mode, p.mp_spent),
                            Chosen::Stay | Chosen::Types(_) => Some(0),
                        }
                        .ok_or("that move is beyond what MASC and the supercharger can give")?
                    } else {
                        0
                    };
                    *boost_sel.borrow_mut() = boost_named(b, mover, a, needs)?;
                    Ok(c)
                },
            )
        };
        b.buildings.on_purpose = smash.get().then_some(mover);
        if drop.get() {
            self.drop = Some(mover);
        }
        if eject.get() {
            self.eject = Some(mover);
            self.drop = None;
        }
        let mut drawn_gate: Option<PathGate> = None;
        if let Chosen::Types(t) = &chosen {
            crate::types_choice::set(b, mover, t);
            self.types_changed = true;
            return (None, String::new(), PathGate::default(), Vec::new());
        }
        let pick = match chosen {
            Chosen::Types(_) => None,
            Chosen::End(i) => Some((opts[i].pick(), "chosen by the player")),
            Chosen::Drawn(p, psrs, hazard) => {
                drawn_gate = Some(PathGate { psrs: Some(psrs), hazard: Some(hazard) });
                Some((p, "route drawn by the player"))
            }
            Chosen::Attack(p) => Some((p, "charge / death from above, chosen by the player")),
            Chosen::Stay => opts.iter().find(|o| o.mode == "Stand Still").map(|o| (o.pick(), "player stays put")),
        };
        match pick {
            Some((pick, note)) => {
                // a drawn route's own PSRs and hazard; any other pick's are the search's (the cheapest it knows)
                let gate = match drawn_gate {
                    Some(g) => g,
                    None => {
                        let (psrs, hazard) = with_boosts(b, mover, boost, |b| crate::ranged_combat::path_notes(b, mover, &pick, standup_mp, entry_edge));
                        PathGate { psrs, hazard }
                    }
                };
                (Some(pick), note.into(), gate, boost_sel.take())
            }
            None => (None, "player stays put".into(), PathGate::default(), Vec::new()),
        }
    }

    /// The physical attack question about `target` (None: no enemy to hit), with the buildings beside the unit.
    fn blows(&mut self, b: &mut Battle, attacker: UnitId, target: Option<UnitId>) -> PhysicalChoice {
        if b.is_destroyed(attacker) || target.is_some_and(|t| b.is_destroyed(t) || crate::hex_share::too_close(b, attacker, t)) {
            return None;
        }
        // THE PHYSICAL ATTACK BOXES (the owner, 2026-11-26; INTEGRATION__UI_SYNC.md Section 14, J): every attack the unit could make on EVERY
        // adjacent enemy (a punch may go at a secondary target: Core p.82 lets each arm punch a target in its own side arc), and the usual
        // ones it cannot make with the reason (pp.77, 81-83). The engine asked about `target`; the answer may name others.
        let mut foes: Vec<UnitId> = crate::forces::enemies_of(b, attacker).into_iter().filter(|&e| !b.is_destroyed(e) && (crate::forces::distance(b, attacker, e) == Some(1) || crate::hex_share::may_kick_here(b, attacker, e))).collect();
        if let Some(t) = target.filter(|t| !foes.contains(t)) {
            foes.insert(0, t);
        }
        let mut by_target: Vec<(UnitId, i64, crate::physical::Opts)> = Vec::new();
        for &e in &foes {
            if b.units[e].dfa.is_some() {
                continue;
            }
            let g = crate::physical::attack_options(b, attacker, e, None);
            let base = crate::physical::base_tn_for(b, attacker, e);
            by_target.push((e, base, g));
        }
        // a unit with a booby trap is asked even with nothing to hit: the trap is among its weapons (the owner, 2026-12-10)
        let anybody = by_target.iter().any(|(_, _, g)| !g.is_empty());
        // CORE_BUILDINGS / HYBRID_BUILDINGS: the buildings beside it are targets too (Core p.135). With no enemy to hit the unit is asked only where it plainly means
        // something: an enemy in or on the building, or its own weapons hit it this turn. (Else every 'Mech in a city would be asked every turn.)
        let mut walls = crate::physical::building_options(b, attacker);
        if !anybody {
            let foes = crate::forces::enemies_of(b, attacker);
            walls.retain(|(l, _)| b.buildings.last.contains(&(attacker, l.clone())) || foes.iter().any(|f| !b.units[*f].destroyed && b.units[*f].hex.as_deref().is_some_and(|h| crate::hex_geometry::ground_label(h) == l)));
        }
        if !anybody && walls.is_empty() && (target.is_none() || crate::booby::box_json(b, attacker).is_none()) {
            return None;
        }
        let (groups, base) = by_target.iter().find(|(e, _, _)| Some(*e) == target).map(|(_, base, g)| (g.clone(), *base)).unwrap_or_default();
        let kinds: Vec<Value> = groups
            .iter()
            .map(|(k, opts)| {
                json!({"kind": k, "options": opts.iter().map(|o| json!({"name": o.name, "tn": base + o.mod_, "damage": o.damage.f(), "table": o.table, "heat": o.heat, "limb": o.limb})).collect::<Vec<_>>()})
            })
            .collect();
        let mut attacks: Vec<Value> = Vec::new();
        let mut blocked: Vec<Value> = Vec::new();
        for (e, base_e, g) in &by_target {
            for (k, opts) in g {
                for o in opts {
                    let mut parts = crate::physical::base_parts_for(b, attacker, *e);
                    crate::physical::own_parts(&mut parts, &b.units[*e], o);
                    attacks.push(json!({"kind": k, "name": o.name, "limb": o.limb, "target": e, "tn": base_e + o.mod_, "parts": crate::tn_parts::json(&parts), "damage": o.damage.f(), "effect": push_effect(b, attacker, *e, o), "heat": o.heat}));
                }
            }
            for (k, limbs, name) in [("punch", vec!["Left Arm"], "punch (Left Arm)"), ("punch", vec!["Right Arm"], "punch (Right Arm)"), ("push", vec!["Left Arm", "Right Arm"], "push"), ("kick", vec!["Left Leg"], "kick (Left Leg)"), ("kick", vec!["Right Leg"], "kick (Right Leg)")] {
                let offered = g.get(k).is_some_and(|os| os.iter().any(|o| limbs.iter().all(|l| o.limb.iter().any(|x| x == l))));
                if !offered && b.units[attacker].locations.contains_key(limbs[0]) {
                    blocked.push(json!({"kind": k, "name": name, "limb": limbs, "target": e, "why": physical_blocked_why(b, attacker, *e, k, &limbs)}));
                }
            }
        }
        for (l, g) in &walls {
            for (k, opts) in g {
                for o in opts {
                    attacks.push(json!({"kind": k, "name": o.name, "limb": o.limb, "target": l, "damage": o.damage.f(), "heat": o.heat}));
                }
            }
        }
        let req = json!({"kind": "physical", "unit": attacker, "name": name(b, attacker), "target": target, "target_name": target.map(|t| name(b, t)), "base_tn": base, "kinds": kinds, "attacks": attacks, "blocked": blocked, "booby": crate::booby::box_json(b, attacker)});
        let pick: Option<Vec<PhysOption>> = self.ask(b, req, |_, _| None, |b, a| {
            crate::booby::arm_if_asked(b, attacker, a);
            // the overlay page: {"attacks": [{kind, name, target}]}; the older answer {"kind": "punch" | ...} is still taken
            if let Some(list) = a["attacks"].as_array() {
                if list.is_empty() {
                    return Ok(None);
                }
                let mut out: Vec<PhysOption> = Vec::new();
                for x in list {
                    if let Some(l) = x["target"].as_str() {
                        let g = walls.iter().find(|w| w.0 == l).map(|w| &w.1).ok_or_else(|| format!("no building in reach at {}", l))?;
                        let (k, nm) = (x["kind"].as_str().unwrap_or(""), x["name"].as_str().unwrap_or(""));
                        out.push(g.get(k).and_then(|os| os.iter().find(|o| o.name == nm)).cloned().ok_or_else(|| format!("no '{}' attack on that building", nm))?);
                        continue;
                    }
                    let (k, nm, t) = (x["kind"].as_str().unwrap_or(""), x["name"].as_str().unwrap_or(""), x["target"].as_u64().map(|t| t as UnitId).or(target).ok_or("which target?")?);
                    let g = by_target.iter().find(|(e, _, _)| *e == t).map(|(_, _, g)| g).ok_or_else(|| format!("unit {} is not in reach", t))?;
                    let mut o = g.get(k).and_then(|os| os.iter().find(|o| o.name == nm)).cloned().ok_or_else(|| format!("no '{}' attack on that unit", nm))?;
                    if Some(t) != target {
                        o.target = Some(t);
                    }
                    out.push(o);
                }
                if let Some(o) = out.iter().enumerate().find(|(i, o)| out[..*i].iter().any(|p| p.limb.iter().any(|l| o.limb.contains(l)))) {
                    return Err(format!("{} uses a limb that already attacks", o.1.name));
                }
                // one type of physical attack a turn, except punching with one or both arms (Core p.77)
                let first = list[0]["kind"].as_str().unwrap_or("");
                if list.iter().any(|x| x["kind"].as_str() != Some(first)) || (first != "punch" && out.len() > 1) {
                    return Err("only one type of physical attack a turn, except punching with both arms".into());
                }
                return Ok(Some(out));
            }
            match a["kind"].as_str() {
                None => Ok(None),
                Some(k) if groups.contains_key(k) => {
                    let opts = groups.get(k).unwrap().clone();
                    // punches may use both arms; any other kind swings once (the best of its options by damage)
                    Ok(Some(if k == "punch" { opts } else { vec![opts.iter().max_by(|x, y| crate::fcmp::fcmp(x.damage.f(), y.damage.f())).unwrap().clone()] }))
                }
                Some(k) => Err(format!("no '{}' attack is possible", k)),
            }
        });
        let chosen = pick?;
        Some((base, chosen, ArcAction { ..crate::arcs::current_action(&b.units[attacker]) }))
    }
}

impl Controller for Screen {
    // the person decides again after a failed stand or a fall (G3)
    fn decides_each_stand(&self) -> bool {
        true
    }

    fn move_order(&mut self, b: &mut Battle, candidates: &[UnitId], _inner: &mut GladiatorBots) -> UnitId {
        let cands: Vec<UnitId> = candidates.to_vec();
        let req = json!({"kind": "move_order", "candidates": cands});
        // While the person looks over the candidates the page may ask for any of them: "reach" (what the unit could do, in the
        // movement question's own form) and "path" (a route). The answer may carry the move chosen for the unit ("plan").
        let mut views: std::collections::HashMap<(UnitId, bool), (MoveView, Option<Vec<String>>)> = Default::default();
        let (unit, plan) = self.ask(
            b,
            req,
            |b, q| {
                let kind = q["q"].as_str()?;
                if kind != "reach" && kind != "path" && kind != "way" && kind != "types" {
                    return None;
                }
                let u = q["unit"].as_u64()? as usize;
                if !cands.contains(&u) {
                    return Some(json!({"error": "that unit is not waiting to move"}));
                }
                // another height, form or passenger list for its move (`types_choice`): the page then asks for its reach again
                if kind == "types" {
                    crate::types_choice::set(b, u, &q["set"]);
                    views.retain(|k, _| k.0 != u);
                    return Some(json!({"ok": true}));
                }
                // A PRONE unit's move is planned as if it stood at the first try (2 MP spent, Core p.51): the same view the stand-up question
                // gives, with the number the stand needs, so the person plans the whole move now and confirms it once (the owner, 2026-11-27: "plan
                // out their movement as if they succeed on their PSRs"). The plan rides on the answer into the stand-up question (`stand_up`).
                let prone = b.units[u].prone;
                let stand_mp = if prone { Some((crate::orchestrator::prone_mp_left(&b.units[u]) - 2).max(0)) } else { None };
                // "run": true = the person declares a run for the stand, whatever the move costs (`stand_points`)
                let run = prone && q["run"].as_bool() == Some(true);
                let points = if prone { stand_points(b, u, run) } else { -1 };
                if let std::collections::hash_map::Entry::Vacant(e) = views.entry((u, run)) {
                    let edge = if b.units[u].hex.is_none() { b.units[u].home_edge.clone() } else { None };
                    let boost = boost_possible(b, u, stand_mp);
                    let v = crate::types_choice::looking(b, u, |b| with_stand(b, u, points, |b| with_move_context(b, u, |b| move_view(b, u, stand_mp, edge.as_deref(), boost))));
                    e.insert((v, edge));
                }
                let (v, edge) = &views[&(u, run)];
                if kind == "reach" {
                    if prone {
                        let tn = b.with_piloting(u, |b| {
                            let m = &b.units[u];
                            b.piloting + crate::piloting_rolls::preexisting_modifier(m) + crate::piloting_rolls::special_case_modifier(m) + crate::piloting_rolls::STAND_UP_MODIFIER
                        });
                        return Some(json!({"view": v.req, "stand": {"tn": tn}}));
                    }
                    return Some(json!({"view": v.req}));
                }
                if kind == "way" {
                    let boost = boost_possible(b, u, stand_mp);
                    return Some(crate::types_choice::looking(b, u, |b| with_stand(b, u, points, |b| with_move_context(b, u, |b| with_boosts(b, u, boost, |b| way_query(b, u, q, boost, edge.as_deref(), stand_mp))))));
                }
                let boost = boost_possible(b, u, stand_mp);
                let r = crate::types_choice::looking(b, u, |b| with_stand(b, u, points, |b| with_move_context(b, u, |b| with_boosts(b, u, boost, |b| v.route(b, u, q, stand_mp, edge.as_deref(), boost)))));
                Some(r.unwrap_or_else(|| json!({"error": "no route"})))
            },
            |_, a| {
                let u = a["unit"].as_u64().ok_or("which unit?")? as usize;
                if cands.contains(&u) { Ok((u, a.get("plan").filter(|p| p.is_object()).cloned())) } else { Err("that unit is not waiting to move".to_string()) }
            },
        );
        self.plan = plan.map(|p| (unit, p));
        unit
    }

    /// Which of the person's units declares fire at this selection (Core p.56, Declaration Order: the side whose turn it is picks ANY of its
    /// units that has not declared, one at a time). Like `move_order`: the person looks at any candidate's fire screen (the same queries as the
    /// target question, for the unit named in each) and makes a plan; NOTHING is declared until the answer comes, `{"unit", "target"}`, which
    /// is the chosen unit and its plan's first target (the page's plan plays on from there, as it does after a target question).
    fn fire_order(&mut self, b: &mut Battle, candidates: &[UnitId], _inner: &mut GladiatorBots) -> UnitId {
        let cands: Vec<UnitId> = candidates.to_vec();
        let enemies_of_unit = |b: &mut Battle, u: UnitId| -> Vec<UnitId> { crate::forces::enemies_of(b, u).into_iter().filter(|&e| b.units[e].hex.is_some() && !b.is_destroyed(e)).collect() };
        // for each candidate what its target question would carry: the enemies it could fire at, and the spots its team has set
        let mut fire = serde_json::Map::new();
        for &u in &cands {
            let list: Vec<Value> = enemies_of_unit(b, u).iter().map(|&e| json!({"id": e, "name": name(b, e), "distance": crate::forces::distance(b, u, e)})).collect();
            let team = b.units[u].team.clone().unwrap_or_default();
            fire.insert(u.to_string(), json!({"unit": u, "name": name(b, u), "enemies": list, "hexes": true, "spots": crate::spotting::spots_json(b, &team)}));
        }
        let req = json!({"kind": "fire_order", "candidates": cands, "fire": fire});
        let (cs, cs2) = (cands.clone(), cands.clone());
        let (unit, plan) = self.ask(
            b,
            req,
            move |b, q| {
                if !matches!(q["q"].as_str(), Some("preview") | Some("set") | Some("spotters") | Some("spot")) {
                    return None;
                }
                let u = q["unit"].as_u64()? as usize;
                if !cs.contains(&u) {
                    return Some(json!({"error": "that unit is not waiting to declare fire"}));
                }
                let enemies = enemies_of_unit(b, u);
                target_query(b, u, &enemies, q, None)
            },
            move |_, a| {
                let u = a["unit"].as_u64().ok_or("which unit?")? as usize;
                if !cs2.contains(&u) {
                    return Err("that unit is not waiting to declare fire".to_string());
                }
                // the plan's first target (null: the unit holds fire); without one the unit's own target question follows
                Ok((u, a.get("target").map(|_| a.clone())))
            },
        );
        self.fire_plan = plan.map(|p| (unit, p));
        unit
    }

    fn stand_up(&mut self, b: &mut Battle, mover: UnitId) -> bool {
        let tn = b.with_piloting(mover, |b| {
            let m = &b.units[mover];
            b.piloting + crate::piloting_rolls::preexisting_modifier(m) + crate::piloting_rolls::special_case_modifier(m) + crate::piloting_rolls::STAND_UP_MODIFIER
        });
        let m = &b.units[mover];
        // the MP it has left: all its running MP at the start of its move; fewer after a failed attempt or a fall partway through a move,
        // when the question is asked AGAIN (G3, the owner 2026-11-26): "spent" is then above 0 and the page reports the failure from the log
        let run = crate::orchestrator::prone_mp_left(m);
        let again = m.mp_spent > 0;
        let req = json!({"kind": "stand_up", "unit": mover, "name": name(b, mover), "tn": tn, "run": run, "spent": m.mp_spent, "again": again, "pilot_hits": m.pilot_hits, "hex": m.hex});
        // Standing is part of the move (bug A2, the owner 2026-11-22: "I should be able to undo a plan of stand"): while this question
        // waits the page may ask "reach" / "path" for the moves the unit would have after standing at the first attempt (2 MP spent,
        // p.51; any facing free, the engine's start facings), and answer with the stand and the move together ("plan"). Nothing is
        // rolled until that answer comes, so the plan can be undone freely. If the stand takes more attempts the plan may no longer
        // fit the MP left: the movement question then says so and asks again (ask_with's preset).
        // WALK OR RUN is declared with the stand (Core pp.44, 51; the owner, 2026-12-22): the views are of the mode each move would declare, and
        // "run": true asks for those of a run declared outright (more attempts). Asked again, the mode is the one declared before the first try.
        let left = (run - 2).max(0);
        let views: Vec<(i64, MoveView)> = [false, true]
            .iter()
            .map(|&r| {
                let p = stand_points(b, mover, r);
                (p, with_stand(b, mover, p, |b| move_view(b, mover, Some(left), None, false)))
            })
            .collect();
        let which = |q: &Value| usize::from(q["run"].as_bool() == Some(true));
        self.stand_plan = None;
        self.stand_walks = None;
        self.prone_facing = None;
        // the facings it could turn to if it stays prone, with their cost (1 MP a hexside, p.51)
        let turns: Vec<Value> = ["N", "NE", "SE", "S", "SW", "NW"]
            .iter()
            .filter_map(|f| crate::orchestrator::prone_turn_cost(&b.units[mover], f).map(|(mp, mode)| json!({"facing": f, "mp": mp, "mode": mode})))
            .collect();
        let mut req = req;
        req["prone_turns"] = json!(turns);
        // the careful stand (TO:AR p.22): one attempt, the whole Movement Phase (counts as walked); -2 with more than 2 Walking MP
        let walk = ms::compute_walk_mp(&b.units[mover]);
        // the modes the stand may be declared in: a walk needs the 2 MP of one attempt (with fewer it is Minimum Movement, always a run), a unit
        // that is to clear a jam may only walk (p.183), and asked again it is the mode declared before the first attempt
        let modes: Vec<&str> = if again {
            vec![if b.units[mover].move_mode == "Walk" { "Walk" } else { "Run" }]
        } else if walk < 2 {
            vec!["Run"]
        } else if crate::fire_modes::walk_only_for_unjam(&b.units[mover]) {
            vec!["Walk"]
        } else {
            vec!["Walk", "Run"]
        };
        req["modes"] = json!(modes);
        req["careful"] = json!({"available": walk > 0 && !again, "tn": tn + if walk > crate::piloting_rolls::CAREFUL_STAND_FREE_MP { crate::piloting_rolls::CAREFUL_STAND_MODIFIER } else { 0 }, "walk": walk});
        // a move planned while the unit was still being chosen (move_order's answer carries it) answers this question at once: stand and
        // go. Nothing was rolled before this point. If the stand or the walk fails, the question is asked again from where it stands.
        let preset = match self.plan.take() {
            Some((u, p)) if u == mover && !again => Some(json!({"stand": true, "plan": p})),
            other => {
                self.plan = other;
                None
            }
        };
        let (stand, plan, facing, careful, eject, walks) = self.ask_with(
            b,
            req,
            preset,
            |b, q| match q["q"].as_str() {
                Some("reach") if q["unit"].as_u64().is_none_or(|u| u as usize == mover) => Some(json!({"view": views[which(q)].1.req})),
                Some("path") => Some(with_stand(b, mover, views[which(q)].0, |b| views[which(q)].1.route(b, mover, q, Some(left), None, false)).unwrap_or_else(|| json!({"error": "no route"}))),
                // waypoints for the move after standing (the owner, 2026-12-13): the MP left after the first attempt, from any facing it may stand in
                Some("way") if q["unit"].as_u64().is_none_or(|u| u as usize == mover) => Some(with_stand(b, mover, views[which(q)].0, |b| way_query(b, mover, q, false, None, Some(left)))),
                _ => None,
            },
            |b, a| {
                // EJECT from the ground (the owner, 2026-12-12; LATER-g): the unit stays prone and the pilot goes
                let eject = a["eject"].as_bool() == Some(true);
                let stand = if eject { false } else { a["stand"].as_bool().ok_or_else(|| "stand up, or stay prone?".to_string())? };
                // staying prone, it may turn (p.51)
                let facing = match a["facing"].as_str().filter(|_| !stand) {
                    Some(f) if f != b.units[mover].facing => {
                        crate::orchestrator::prone_turn_cost(&b.units[mover], f).ok_or_else(|| format!("it cannot turn to face {} on the ground this turn", f))?;
                        Some(f.to_string())
                    }
                    _ => None,
                };
                let plan = a.get("plan").filter(|p| stand && p.is_object()).cloned();
                let careful = stand && a["careful"].as_bool() == Some(true);
                // the declared mode: named, or the planned move's, or (an answer that says nothing of it, as in an older saved game) a run
                let planned = plan.as_ref().and_then(|p| p["mode"].as_str()).filter(|m| *m == "Walk" || *m == "Run").map(str::to_string);
                let mode = a["mode"].as_str().or(planned.as_deref()).unwrap_or(modes[modes.len() - 1]);
                if stand && !careful {
                    if !modes.contains(&mode) {
                        return Err(format!("it cannot stand up on a {} now", mode.to_lowercase()));
                    }
                    if planned.as_deref().is_some_and(|p| p != mode) {
                        return Err(format!("that move is not a {}", mode.to_lowercase()));
                    }
                }
                Ok((stand, plan, facing, careful, eject, stand && mode == "Walk"))
            },
        );
        self.stand_plan = plan.map(|p| (mover, p));
        self.stand_walks = if walks { Some(mover) } else { None };
        self.prone_facing = facing.map(|f| (mover, f));
        self.careful = if careful { Some(mover) } else { None };
        self.eject = if eject { Some(mover) } else { None };
        stand
    }

    fn stands_walking(&mut self, _b: &mut Battle, mover: UnitId) -> bool {
        self.stand_walks.take() == Some(mover)
    }

    fn careful_stand(&mut self, _b: &mut Battle, mover: UnitId) -> bool {
        self.careful.take() == Some(mover)
    }

    fn eject(&mut self, _b: &mut Battle, mover: UnitId) -> bool {
        self.eject.take() == Some(mover)
    }

    fn drop_prone(&mut self, _b: &mut Battle, mover: UnitId) -> bool {
        self.drop.take() == Some(mover)
    }

    fn prone_turn(&mut self, _b: &mut Battle, mover: UnitId) -> Option<String> {
        match self.prone_facing.take() {
            Some((u, f)) if u == mover => Some(f),
            _ => None,
        }
    }

    fn before_move(&mut self, b: &mut Battle, mover: UnitId) -> Option<String> {
        // jump on the mechanical jump boosters this turn? (TO:AUE p.105: no heat, same facing, no DFA, never together with the jets)
        if !b.units[mover].prone && ms::compute_mechanical_jump_booster_mp(&b.units[mover]) > 0 {
            let req = json!({"kind": "jump_boost", "unit": mover, "name": name(b, mover), "equipment": equipment_json(b, mover)});
            let on: bool = self.ask(b, req, |_, _| None, |_, a| a["use"].as_bool().ok_or("jump on the boosters this turn?".to_string()));
            b.units[mover].jump_boosters_on = on;
        }
        // MASC / a supercharger are no longer asked up front: the person names them with the destination (`movement`, `boost_named`)
        None
    }

    fn decides_boost(&self) -> bool {
        true
    }

    fn take_boost_failures(&mut self, _mover: UnitId) -> Vec<&'static str> {
        std::mem::take(&mut self.boost_failed)
    }

    /// The movement question, with MASC / a supercharger decided together with the destination (the owner, 2026-12-02): the screen offers every
    /// hex the working systems could reach, marks the ones that need them, and the answer names the systems for the move it chose; each named
    /// system is rolled NOW (Core p.204: before the 'Mech moves). A failure that leaves the chosen move out of reach asks the move again.
    fn movement(&mut self, b: &mut Battle, mover: UnitId, _other: UnitId, _moves_first: bool, standup_mp: Option<i64>, entry_edge: Option<&[String]>, _inner: &mut GladiatorBots) -> (Option<Pick>, String, PathGate) {
        self.boost_rolled = None;
        self.boost_failed.clear();
        let mut note: Option<String> = None;
        // the unit as it was before any choice of height or form, so that another choice starts from there
        let mut types_open = standup_mp.is_none() && entry_edge.is_none() && crate::types_choice::concerns(b, mover);
        let before = if types_open { Some((b.units[mover].kind_data.clone(), b.units[mover].shift.clone())) } else { None };
        loop {
            let said = if types_open {
                (b.units[mover].kind_data, b.units[mover].shift) = before.clone().expect("kept above");
                crate::types_choice::apply(b, mover)
            } else {
                Vec::new()
            };
            let boost = boost_possible(b, mover, standup_mp) && self.boost_rolled != Some(mover);
            let (pick, why, gate, named) = self.movement_once(b, mover, standup_mp, entry_edge, boost, note.take(), types_open);
            if std::mem::take(&mut self.types_changed) {
                continue;
            }
            types_open = false;
            for line in said {
                b.log(line);
            }
            if named.is_empty() {
                return (pick, why, gate);
            }
            let failed = equip::roll_chosen_boosters(b, mover, &named);
            self.boost_rolled = Some(mover);
            self.boost_failed.extend(failed.iter().copied());
            let run = ms::compute_running_mp(&b.units[mover]);
            if pick.as_ref().is_none_or(|p| p.mode != "Run" || p.mp_spent <= run) {
                return (pick, why, gate);
            }
            let what: Vec<&str> = failed.iter().map(|k| if *k == "masc" { "MASC" } else { "The supercharger" }).collect();
            note = Some(format!("{} failed: the 'Mech can run {} MP this turn. Choose another move.", what.join(" and "), run));
        }
    }

    fn deploy(&mut self, b: &mut Battle, u: UnitId, good: &[String]) -> Option<(String, String)> {
        const FACINGS: [&str; 6] = ["N", "NE", "SE", "S", "SW", "NW"];
        let hexes: Vec<String> = good.to_vec();
        let req = json!({"kind": "deploy", "unit": u, "name": name(b, u), "hexes": hexes, "facing": b.units[u].facing});
        Some(self.ask(b, req, |_, _| None, |_, a| {
            let h = a["hex"].as_str().ok_or("which hex?")?;
            let f = a["facing"].as_str().unwrap_or("N");
            if !hexes.iter().any(|x| x == h) {
                return Err(format!("{} is not in your deployment area (or is taken)", h));
            }
            if !FACINGS.contains(&f) {
                return Err("which way does it face?".to_string());
            }
            Ok((h.to_string(), f.to_string()))
        }))
    }

    /// No spotting question for a person (the owner, 2026-12-03: "Spotting is a special action"): their spots are set while a unit is
    /// asked for its target (the `spotters` / `spot` queries of `target_query`; spotting.rs `set_person_spot`).
    fn spot(&mut self, _b: &mut Battle, _u: UnitId, _inner: &mut GladiatorBots) -> Option<(UnitId, bool)> {
        None
    }
    fn spot_aim(&mut self, _b: &mut Battle, _u: UnitId, _inner: &mut GladiatorBots) -> Option<(Aim, bool)> {
        None
    }

    /// The Devices step (chaff.rs): chaff pods and mine dispensers, before any TAG roll (the owner, 2026-12-10). The page shows them on the weapons grid;
    /// the answer is {"chaff": id|null, "mines": [{"id", "hex"}]}.
    fn device(&mut self, b: &mut Battle, u: UnitId, offer: &crate::chaff::DeviceOffer) -> Option<crate::chaff::DeviceAnswer> {
        let req = json!({"kind": "device", "unit": u, "name": name(b, u), "chaff": offer.chaff, "mines": offer.mines, "mine_hexes": offer.mine_hexes, "detonate": offer.detonate, "suits": b.units[u].infantry().is_some(),
            "mine_kinds": offer.mines.iter().map(|&i| (i.to_string(), json!(format!("{}{}", b.units[u].infantry().and_then(|d| d.tools.iter().find(|t| t.item == i)).and_then(|t| t.carriers.first()).map_or(String::new(), |t| format!("trooper {}: ", t)), crate::mine_dispenser::words(crate::mine_dispenser::loaded(b, u, i)))))).collect::<serde_json::Map<_, _>>()});
        let (pods, dispensers, hexes) = (offer.chaff.clone(), offer.mines.clone(), offer.mine_hexes.clone());
        let fields = offer.detonate.clone();
        let ans = self.ask(b, req, |_, _| None, |_, a| {
            let chaff = match a["chaff"].as_u64() {
                Some(i) if pods.contains(&(i as usize)) => Some(i as usize),
                Some(_) => return Err("that chaff pod is not available".to_string()),
                None => None,
            };
            let mut mines: Vec<(usize, String)> = Vec::new();
            for m in a["mines"].as_array().map(|v| v.as_slice()).unwrap_or(&[]) {
                let (Some(i), Some(h)) = (m["id"].as_u64().map(|x| x as usize), m["hex"].as_str()) else { return Err("a mine needs a dispenser and a hex".to_string()) };
                if !dispensers.contains(&i) || mines.iter().any(|x| x.0 == i) {
                    return Err("that mine dispenser is not available (one shot a turn from each)".to_string());
                }
                if !hexes.iter().any(|x| x == h) {
                    return Err("lay the mine in the hex where the move started or ended".to_string());
                }
                mines.push((i, h.to_string()));
            }
            let detonate: Vec<String> = a["detonate"].as_array().into_iter().flatten().filter_map(|x| x.as_str()).map(String::from).collect();
            if detonate.iter().any(|h| !fields.contains(h)) {
                return Err("those mines cannot be set off now".to_string());
            }
            Ok(crate::chaff::DeviceAnswer { chaff, mines, detonate })
        });
        Some(ans)
    }

    fn tag(&mut self, b: &mut Battle, attacker: UnitId, cands: &[crate::tag::TagCandidate]) -> Option<(UnitId, &'static str)> {
        let cand_json = |b: &Battle, cs: &[crate::tag::TagCandidate]| -> Vec<Value> {
            cs.iter().map(|c| json!({"id": c.target, "name": name(b, c.target), "tn_mech": c.tn_mech, "tn_hex": c.tn_hex, "distance": crate::forces::distance(b, attacker, c.target)})).collect()
        };
        let hex_json = |b: &Battle, hs: &[crate::tag::TagHex]| -> Vec<Value> { hs.iter().map(|h| json!({"hex": h.hex, "tn": h.tn, "weapon": b.units[attacker].items[h.weapon].name})).collect() };
        let list = cand_json(b, cands);
        // bare hexes the team's artillery, Thunder ammunition, cannons or LRM 15/20s (mines) could use (tag.rs `hex_use`)
        let ground = crate::tag::hex_targets(b, attacker);
        let hexes = hex_json(b, &ground);
        // TWIST OR FLIP BEFORE TAG (Core p.53; P34, the owner 2026-12-12): each twist / arm flip the unit may declare first, with what it could TAG
        // then. The page draws them as arrows on the unit's hex; the answer's `twist` / `flip` picks one, declared before the roll.
        let stances = crate::tag::twist_stances(b, attacker);
        let stance_json: Vec<Value> = stances.iter().map(|st| json!({"twist": st.action.twist, "flip": st.action.flip, "candidates": cand_json(b, &st.cands), "hexes": hex_json(b, &st.hexes)})).collect();
        let req = json!({"kind": "tag", "unit": attacker, "name": name(b, attacker), "candidates": list, "hexes": hexes, "stances": stance_json});
        // what may be designated in each stance: the unit as it stands first (None), then each twist / flip
        let mut offers: Vec<(Option<crate::mech_state::ArcAction>, Vec<(UnitId, bool, bool)>, Vec<String>)> =
            vec![(None, cands.iter().map(|c| (c.target, c.tn_mech.is_some(), c.tn_hex.is_some())).collect(), ground.into_iter().map(|h| h.hex).collect())];
        for st in stances {
            offers.push((Some(st.action), st.cands.iter().map(|c| (c.target, c.tn_mech.is_some(), c.tn_hex.is_some())).collect(), st.hexes.into_iter().map(|h| h.hex).collect()));
        }
        self.ask(b, req, |_, _| None, |b, a| {
            let twist = a["twist"].as_i64().unwrap_or(0);
            let flip = a["flip"].as_bool() == Some(true);
            let (action, cs, labels) = if twist == 0 && !flip {
                &offers[0]
            } else {
                offers.iter().find(|o| o.0.as_ref().is_some_and(|x| x.twist == twist && x.flip == flip)).ok_or_else(|| "it cannot twist or flip that way before its TAG".to_string())?
            };
            let pick: Option<(UnitId, &'static str)> = match a["target"].as_u64() {
                None => match a["hex"].as_str() {
                    Some(h) if labels.iter().any(|l| l == h) => {
                        b.tag_hex_pick = Some(h.to_string());
                        None
                    }
                    Some(_) => return Err("TAG cannot designate that hex".to_string()),
                    None => return Ok(None), // no TAG this turn: no twist or flip is declared either
                },
                Some(t) => {
                    let aim = if a["aim"].as_str() == Some("hex") { "hex" } else { "mech" };
                    match cs.iter().find(|c| c.0 == t as usize) {
                        Some(c) if (aim == "hex" && c.2) || (aim == "mech" && c.1) => Some((t as usize, aim)),
                        _ => return Err("TAG cannot designate that".to_string()),
                    }
                }
            };
            if let Some(act) = action {
                crate::tag::declare_stance(b, attacker, act);
            }
            Ok(pick)
        })
    }

    /// The homing question (Core p.190; the owner, 2026-12-06): which TAG-designated target one homing round is assigned to. Asked once per round,
    /// `number` of `of`, after the unit that fired it has committed its fire plan; the page lists the targets (a designated hex shows as the hex).
    fn homing_target(&mut self, b: &mut Battle, attacker: UnitId, weapon: usize, cands: &[crate::artillery::HomingCand], number: usize, of: usize) -> usize {
        let list: Vec<Value> = cands
            .iter()
            .map(|c| match &c.hex {
                Some(h) => json!({"id": c.target, "name": format!("hex {}", h), "aim": c.aim, "hex": h, "distance": c.distance, "bare": true}),
                None => json!({"id": c.target, "name": name(b, c.target), "aim": c.aim, "hex": b.units[c.target].hex, "distance": c.distance}),
            })
            .collect();
        let req = json!({"kind": "homing", "unit": attacker, "name": name(b, attacker), "weapon": b.units[attacker].items[weapon].name, "number": number, "of": of, "candidates": list});
        let ids: Vec<(usize, Option<String>)> = cands.iter().map(|c| (c.target, c.hex.clone())).collect();
        self.ask(b, req, |_, _| None, |_, a| match a["target"].as_u64().and_then(|t| ids.iter().position(|i| i.0 == t as usize && i.1.as_deref() == a["hex"].as_str())) {
            Some(k) => Ok(k),
            None => Err("pick one of the listed targets".to_string()),
        })
    }

    /// The tied ammo bins (Core p.107; Batch 4, the owner 2026-12-13: "the rare pick for a person"): when heat sets off an explosion and several bins tie on damage
    /// value and shots left, the controlling player chooses which one explodes.
    fn pick_bin(&mut self, b: &mut Battle, u: UnitId, tied: &[(String, String)]) -> usize {
        let list: Vec<Value> = tied.iter().map(|(l, n)| json!({"loc": l, "name": n})).collect();
        let n = tied.len();
        let req = json!({"kind": "bin_tie", "unit": u, "name": name(b, u), "bins": list});
        self.ask(b, req, |_, _| None, move |_, a| match a["bin"].as_u64() {
            Some(k) if (k as usize) < n => Ok(k as usize),
            _ => Err("pick one of the listed bins".to_string()),
        })
    }

    /// The shield question (Core p.195; the owner, 2026-12-12): raise a shield this attack phase, and which arm's. Asked in "choose" mode.
    fn raise_shield(&mut self, b: &mut Battle, u: UnitId, arms: &[String], phase: &str) -> Option<String> {
        let req = json!({"kind": "shield", "unit": u, "name": name(b, u), "phase": phase, "arms": arms});
        let arms = arms.to_vec();
        self.ask(b, req, |_, _| None, |_, a| match a["arm"].as_str() {
            None => Ok(None),
            Some(x) if arms.iter().any(|y| y == x) => Ok(Some(x.to_string())),
            Some(_) => Err("pick one of the listed arms, or keep the shield lowered".to_string()),
        })
    }

    /// One thing out of a list: an attack at close quarters, brushing a swarm off, a jam to clear.
    fn choice(&mut self, b: &mut Battle, u: UnitId, what: &'static str, phase: &str, text: &str, options: &[String]) -> usize {
        let req = json!({"kind": "choice", "unit": u, "name": name(b, u), "what": what, "phase": phase, "text": text, "options": options});
        let n = options.len();
        self.ask(b, req, |_, _| None, move |_, a| match a["pick"].as_u64() {
            Some(k) if (k as usize) < n => Ok(k as usize),
            _ => Err("pick one of the list".to_string()),
        })
    }

    fn target(&mut self, b: &mut Battle, attacker: UnitId, inner: &mut GladiatorBots) -> Option<UnitId> {
        self.target_aim(b, attacker, inner).and_then(|a| a.unit())
    }

    /// The target question: an enemy, or A HEX (P20, the owner 2026-12-03: "You target the hex, and fire at it with weapons"; Core p.56).
    fn target_aim(&mut self, b: &mut Battle, attacker: UnitId, _inner: &mut GladiatorBots) -> Option<Aim> {
        // a target planned while the unit was being chosen (fire_order's answer) answers this question at once, if it is still legal
        let preset = self.fire_plan.take().filter(|(u, _)| *u == attacker).map(|(_, a)| a);
        // A UNIT THAT DECLARED A CHARGE OR A DEATH FROM ABOVE in the Movement Phase has nothing to ask in the Weapon Attack Phase: it can only hold fire
        // (pp.78-79; the owner, 2026-12-10), so the question is skipped; a booby trap goes with it, the owner 2026-12-10.
        if b.units[attacker].charging.is_some() || b.units[attacker].dfa.is_some() {
            let what = if b.units[attacker].charging.is_some() { "its charge" } else { "its death from above" };
            let n = name(b, attacker);
            b.log(format!("  [Ranged] {}: committed to {} - no ranged attacks this turn (pp.78-79).", n, what));
            return None;
        }
        let enemies: Vec<UnitId> = crate::forces::enemies_of(b, attacker).into_iter().filter(|&e| b.units[e].hex.is_some() && !b.is_destroyed(e)).collect();
        if enemies.is_empty() {
            return None;
        }
        let list: Vec<Value> = enemies.iter().map(|&e| json!({"id": e, "name": name(b, e), "distance": crate::forces::distance(b, attacker, e)})).collect();
        let team = b.units[attacker].team.clone().unwrap_or_default();
        let req = json!({"kind": "target", "unit": attacker, "name": name(b, attacker), "enemies": list, "hexes": true, "spots": crate::spotting::spots_json(b, &team), "booby": crate::booby::box_json(b, attacker)});
        // the page may look at the weapons (their arcs and range bands) and the real to-hit numbers before it picks (the owner, 2026-11-22)
        self.ask_with(b, req, preset, |b, q| target_query(b, attacker, &enemies, q, None), |b, a| {
            crate::booby::arm_if_asked(b, attacker, a);
            match answer_aim(a) {
            None => Ok(None),
            Some(Aim::Unit(t)) if enemies.contains(&t) => Ok(Some(Aim::Unit(t))),
            Some(Aim::Unit(_)) => Err("that is not an enemy you can target".to_string()),
            Some(Aim::Hex(h)) => {
                b.log.quiet += 1;
                let r = crate::hex_attack::prepare(b, attacker, &h, true);
                b.log.quiet -= 1;
                r.map(|_| Some(Aim::Hex(h))).map_err(|why| format!("no attack on that hex: {}", why))
            }
            }
        })
    }

    fn secondary(&mut self, b: &mut Battle, attacker: UnitId, primary: UnitId, done: &[UnitId], inner: &mut GladiatorBots) -> Option<UnitId> {
        let done: Vec<Aim> = done.iter().map(|u| Aim::Unit(*u)).collect();
        self.secondary_aim(b, attacker, &Aim::Unit(primary), &done, inner).and_then(|a| a.unit())
    }

    /// Further targets after the primary: asked again as a target question marked `secondary` until the person answers no target. A hex may be one.
    fn secondary_aim(&mut self, b: &mut Battle, attacker: UnitId, primary: &Aim, done: &[Aim], _inner: &mut GladiatorBots) -> Option<Aim> {
        let all: Vec<UnitId> = crate::forces::enemies_of(b, attacker).into_iter().filter(|&e| b.units[e].hex.is_some() && !b.is_destroyed(e)).collect();
        let open: Vec<UnitId> = all.iter().copied().filter(|e| !done.contains(&Aim::Unit(*e)) && crate::split_fire::refusal(b, attacker, *e).is_none()).collect();
        // with no weapon left to fire there is nothing to ask
        let used = crate::split_fire::state_of(b, attacker).map(|s| s.used.len()).unwrap_or(0);
        if used >= crate::damage_resolution::get_weapons(&b.units[attacker]).len() {
            return None;
        }
        let list: Vec<Value> = open.iter().map(|&e| json!({"id": e, "name": name(b, e), "distance": crate::forces::distance(b, attacker, e)})).collect();
        let team = b.units[attacker].team.clone().unwrap_or_default();
        let req = json!({"kind": "target", "secondary": true, "primary": aim_out(primary), "unit": attacker, "name": name(b, attacker), "enemies": list, "hexes": true, "spots": crate::spotting::spots_json(b, &team)});
        let p = primary.clone();
        let done = done.to_vec();
        self.ask(b, req, |b, q| target_query(b, attacker, &all, q, Some(p.clone())), |b, a| match answer_aim(a) {
            None => Ok(None),
            Some(Aim::Unit(t)) if open.contains(&t) => Ok(Some(Aim::Unit(t))),
            Some(Aim::Unit(_)) => Err("that is not a target you can still fire at".to_string()),
            Some(Aim::Hex(h)) if done.contains(&Aim::Hex(h.clone())) => Err("that hex is already a target".to_string()),
            Some(Aim::Hex(h)) => match crate::split_fire::refusal_aim(b, attacker, &Aim::Hex(h.clone())) {
                Some(why) => Err(why),
                None => Ok(Some(Aim::Hex(h))),
            },
        })
    }

    /// The weapons a person fires at a hex: the declaration question, with the hex's weapon rows (hex_attack.rs).
    fn hex_declaration(&mut self, b: &mut Battle, ctx: &crate::hex_attack::HexCtx) -> crate::hex_attack::HexChoice {
        let attacker = ctx.attacker;
        let req = crate::hex_attack::decl_json(b, ctx);
        self.ask(
            b,
            req,
            |b, q| {
                if q["q"].as_str() != Some("set") {
                    return None;
                }
                apply_weapon_settings(b, attacker, None, q);
                Some(json!({"weapons": crate::hex_attack::weapon_rows(b, ctx)}))
            },
            |b, a| {
                apply_weapon_settings(b, attacker, None, a);
                let rows = crate::hex_attack::weapon_rows(b, ctx);
                let ids: Vec<usize> = a["weapons"].as_array().ok_or("which weapons?")?.iter().filter_map(|v| v.as_u64().map(|x| x as usize)).collect();
                for id in &ids {
                    if !rows.iter().any(|r| r["id"].as_u64() == Some(*id as u64) && r["in_range"].as_bool() == Some(true)) {
                        return Err(format!("weapon {} cannot fire at this hex", id));
                    }
                }
                // the page's flip arrow sends `flip` (Core p.62): carried as the ARM_FLIP twist
                let twist = if a["flip"].as_bool() == Some(true) { Some(crate::hex_attack::ARM_FLIP) } else { a["twist"].as_i64() };
                Ok(crate::hex_attack::HexChoice { weapons: ids, twist })
            },
        )
    }
    fn declaration(&mut self, b: &mut Battle, ctx: &DeclCtx, planner: &mut Planner, attacker: UnitId, target: UnitId, _inner: &mut GladiatorBots) -> DeclChoice {
        let (rows, ..) = weapon_rows(b, ctx, planner, attacker);
        let req = decl_req_json(b, ctx, rows, attacker, target);
        let result: (Vec<usize>, Vec<crate::weapon_selection::Candidate>, Vec<HashSet<usize>>, Option<(usize, i64)>) = {
            let planner_cell = std::cell::RefCell::new(planner);
            self.ask(
                b,
                req,
                |b, q| {
                    if q["q"].as_str() != Some("set") {
                        return None;
                    }
                    apply_weapon_settings(b, attacker, Some(target), q);
                    let mut p = planner_cell.borrow_mut();
                    let (rows, ..) = weapon_rows(b, ctx, &mut p, attacker);
                    Some(json!({"weapons": rows}))
                },
                |b, a| {
                    apply_weapon_settings(b, attacker, Some(target), a);
                    crate::booby::arm_if_asked(b, attacker, a); // the booby trap is a weapon of this phase (TO:AUE p.109)
                    let mut p = planner_cell.borrow_mut();
                    let (_, cands, per_action) = weapon_rows(b, ctx, &mut p, attacker);
                    let ids: Vec<usize> = a["weapons"].as_array().ok_or("which weapons?")?.iter().filter_map(|v| v.as_u64().map(|x| x as usize)).collect();
                    for id in &ids {
                        if !cands.iter().any(|c| c.w == *id) {
                            return Err(format!("weapon {} cannot fire at this target", id));
                        }
                    }
                    // an ARM FLIP the person chose by hand (the answer's `flip`; the page's flip arrow, the owner 2026-12-12): the flip action, whose
                    // arcs the choices list (Core p.62)
                    let flip_pick = if a["flip"].as_bool() == Some(true) {
                        Some(ctx.arc_choices.iter().position(|(_, act)| act.flip).ok_or_else(|| "it cannot flip its arms now".to_string())?)
                    } else {
                        None
                    };
                    // a torso twist the person chose by hand (the answer's `twist`: hexsides to the right, negative to the left)
                    let forced = match a["twist"].as_i64().filter(|_| flip_pick.is_none()) {
                        Some(t) => Some((
                            ctx.arc_choices
                                .iter()
                                .position(|(_, act)| act.twist == t && !act.flip)
                                // a twist that changes nothing for this target: the choice with the same arcs stands for it
                                .or_else(|| ctx.arc_extra.iter().find(|(_, act)| act.twist == t && !act.flip).and_then(|(k, _)| ctx.arc_choices.iter().position(|(ck, _)| ck == k)))
                                .ok_or_else(|| "it cannot twist that way".to_string())?,
                            t,
                        )),
                        None => flip_pick.map(|i| (i, 0)),
                    };
                    Ok((ids, cands, per_action, forced))
                },
            )
        };
        let (ids, cands, per_action, forced) = result;
        // the twist / flip happens by itself (the owner): the first arc action that lets every chosen weapon fire; if none does,
        // the one that lets most fire, and the rest are dropped
        let mut best = (0usize, usize::MAX);
        for (i, un) in per_action.iter().enumerate() {
            let lost = ids.iter().filter(|w| un.contains(w)).count();
            if lost < best.1 {
                best = (i, lost);
            }
        }
        if let Some((i, _)) = forced {
            best = (i, 0);
        }
        let (key, mut action) = ctx.arc_choices[best.0].clone();
        // the twist the person asked for, when it is one that changes nothing for this target, is the action that is applied (same arcs, so same weapons)
        if let Some((_, t)) = forced {
            if let Some((_, x)) = ctx.arc_extra.iter().find(|(k, x)| *k == key && x.twist == t && !x.flip) {
                action = x.clone();
            }
        }
        let fired: Vec<usize> = ids.into_iter().filter(|w| !per_action[best.0].contains(w)).collect();
        let exp: f64 = fired.iter().filter_map(|w| cands.iter().find(|c| c.w == *w)).map(|c| c.value).sum();
        let heat: i64 = fired.iter().filter_map(|w| cands.iter().find(|c| c.w == *w)).map(|c| c.heat).sum();
        DeclChoice { weapons: fired, exp_dmg: exp, weapon_heat: heat, key_torso_arc: key.torso_arc, action, phys_names: vec![], phys_value: 0.0, held: HashSet::default() }
    }

    fn physical(&mut self, b: &mut Battle, attacker: UnitId, target: UnitId, _inner: &mut GladiatorBots) -> PhysicalChoice {
        self.blows(b, attacker, Some(target))
    }

    fn strike_building(&mut self, b: &mut Battle, attacker: UnitId) -> Vec<PhysOption> {
        self.blows(b, attacker, None).map_or_else(Vec::new, |x| x.1)
    }

    fn end_phase(&mut self, b: &mut Battle, u: UnitId, weapon_heat: i64) -> Option<String> {
        // shut down by choice: asked every End Phase, so a restart is always on offer (p.105)
        let held = b.player.unit(&name(b, u)).is_some_and(|c| c.held_off);
        if b.is_destroyed(u) || (b.units[u].shutdown && !held) {
            return None;
        }
        let m = &b.units[u];
        let projected = crate::heat::expected_end_heat(b, u, weapon_heat);
        let eq = equipment_json(b, u);
        let pods = eq["coolant"]["pods"].as_i64().unwrap_or(0);
        let radical = eq["radical"]["live"].as_bool().unwrap_or(false);
        let jam = eq["jammed"].as_array().is_some_and(|j| !j.is_empty());
        // COOLANT PODS / RADICAL HEAT SINKS (the owner, 2026-12-09; engaged in the Heat Phase, Core pp.102-103, 208): the person
        // chooses to flush in the firing phase (the Flush flag). Asked here only when all of these hold: no flush was chosen; heat
        // the person could not foresee arrived during the firing or physical phase (outside heat, or engine hits taken since the
        // Weapon Attack Phase began; heat from the movement phase does not count); and it pushes the expected end heat above the person's tolerance.
        let ch = b.player.unit(&name(b, u));
        let flushed = ch.is_some_and(|c| c.coolant == Some(true) || c.escalating.get(RADICAL_LABEL) == Some(&true));
        let tolerance = ch.and_then(|c| c.heat_tolerance).unwrap_or(4);
        let new_engine_hits = ch.and_then(|c| c.fire_engine_hits).map_or(0, |h| (m.engine_hits.min(2) - h.min(2)).max(0));
        // outside heat counts from the Weapon Attack Phase on (the movement phase's is already on the heat widget), within the 15 cap
        let cap = crate::heat::OUTSIDE_HEAT_CAP;
        let out_then = cap.min(ch.and_then(|c| c.fire_outside_heat).unwrap_or(0));
        let unforeseen = (cap.min(m.outside_heat.unwrap_or(0)) - out_then).max(0) + if m.shutdown { 0 } else { crate::heat::engine_heat_by_hits(new_engine_hits) };
        let surprise = !flushed && (pods > 0 || radical) && unforeseen > 0 && projected > tolerance;
        if !(surprise || jam || held) {
            return None;
        }
        let req = json!({"kind": "end_phase", "unit": u, "name": name(b, u), "equipment": eq,
                         "heat": {"now": m.current_heat, "movement": m.movement_heat, "weapons": weapon_heat, "sinks": ms::compute_heat_dissipation(m), "projected": projected, "unforeseen": unforeseen, "tolerance": tolerance, "flushed": flushed}});
        self.ask(b, req, |_, _| None, |b, a| {
            if let Some(sw) = a.get("switches") {
                apply_switches(b, u, sw);
            }
            Ok(())
        });
        Some(format!("projected heat {}", projected))
    }
}

#[cfg(all(test, not(target_arch = "wasm32")))]
mod query_tests {
    use super::*;

    /// A query sent just before the question is answered, which the battle never takes, is refused at once instead of timing out
    /// (check_web_declplay.py's stalls, 2026-12-17). No battle runs here, so nothing takes the query.
    #[test]
    fn a_query_overtaken_by_the_answer_is_refused_at_once() {
        let g = Arc::new(Game { slot: Mutex::new(Slot::default()), cv: Condvar::new() });
        g.post(&json!({"kind": "target"}));
        let seq = g.slot.lock().unwrap().seq;
        let g2 = g.clone();
        let t0 = std::time::Instant::now();
        let q = std::thread::spawn(move || g2.query(json!({"q": "reach", "unit": 0}), Duration::from_secs(20)));
        while g.slot.lock().unwrap().query.is_none() {
            std::thread::sleep(Duration::from_millis(5));
        }
        g.answer(seq, json!({"target": null})).unwrap();
        let r = q.join().unwrap();
        assert_eq!(r["error"], "no question is waiting");
        assert!(t0.elapsed() < Duration::from_secs(5), "the query waited {:?}", t0.elapsed());
    }
}
