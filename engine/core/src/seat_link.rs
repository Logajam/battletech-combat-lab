//! TWO SEATS AT ONE GAME (online play, P6; the owner, 2026-12-01: "going multiplayer online is our next actual goal"). Not translated
//! from the Python.
//!
//! The lockstep plan: each player's machine runs the WHOLE battle with the same setup, the same seed and the same engine, and
//! the two machines exchange only the answers. Both teams are "human" (`play_blocking`'s `human_teams`), so every question about a
//! person's unit reaches the `Link`; this link sorts them:
//!   - a question about MY team goes to my own screen (`inner`); what I answer (and every query I make that can change the game)
//!     is sent to the other machine as well, in order;
//!   - a question about THEIR team goes to my screen marked `"remote": true` (so the page can show a read-only view and "waiting for
//!     the other player"), and the battle waits for the answer that comes from the other machine.
//! Because the battle is deterministic (the bots' choices, the dice, the check of each answer), both machines see the same questions in
//! the same order, so their battles stay identical. Each machine's `RecordingLink` writes the same order list.
//!
//! What this does NOT do yet (listed so the next step knows): no commit-then-reveal for simultaneous declarations (each side sees the
//! other's question data, and the opponent's answer once it is given), the dice seed is one number both sides were told, and while the
//! other player's question waits only the other player's answers are listened for (my page's own queries wait until it is my turn again).
//! The transport is the `Net` trait: an in-process pair for the tests here, a WebRTC channel or a relay in the browser build.
use std::sync::Arc;

use serde_json::{json, Value};

use crate::play_session::{Incoming, Link};

/// The other machine, as the battle sees it: events out, events in. `recv` blocks until one arrives; None = the other player is gone.
pub trait Net {
    fn send(&self, event: Value);
    fn recv(&self) -> Option<Value>;
}

/// An in-process pair of `Net` ends (two threads in a test, or a local two-seat game).
pub fn pair() -> (ChannelNet, ChannelNet) {
    let (a_tx, a_rx) = std::sync::mpsc::channel();
    let (b_tx, b_rx) = std::sync::mpsc::channel();
    (ChannelNet { tx: a_tx, rx: std::sync::Mutex::new(b_rx) }, ChannelNet { tx: b_tx, rx: std::sync::Mutex::new(a_rx) })
}

pub struct ChannelNet {
    tx: std::sync::mpsc::Sender<Value>,
    rx: std::sync::Mutex<std::sync::mpsc::Receiver<Value>>,
}

impl Net for ChannelNet {
    fn send(&self, event: Value) {
        let _ = self.tx.send(event);
    }
    fn recv(&self) -> Option<Value> {
        self.rx.lock().unwrap().recv().ok()
    }
}

/// The team a question is about: the team of its unit, or (the move order) of its first candidate. None when the request names none.
pub fn request_team(request: &Value) -> Option<String> {
    let id = if request["unit"].is_u64() { &request["unit"] } else { request["candidates"].get(0)? };
    request["units"].as_array()?.iter().find(|u| u["id"] == *id)?["team"].as_str().map(|t| t.to_string())
}

pub struct SeatLink {
    /// my own screen (a page, or a scripted player in a test)
    inner: Arc<dyn Link>,
    net: Arc<dyn Net>,
    /// the team this machine's person plays
    mine: String,
    /// is the question now waiting the other player's?
    remote: std::sync::Mutex<bool>,
}

impl SeatLink {
    pub fn new(inner: Arc<dyn Link>, net: Arc<dyn Net>, my_team: &str) -> SeatLink {
        SeatLink { inner, net, mine: my_team.to_string(), remote: std::sync::Mutex::new(false) }
    }
}

impl Link for SeatLink {
    fn post(&self, request: &Value) {
        let theirs = request_team(request).is_some_and(|t| t != self.mine);
        *self.remote.lock().unwrap() = theirs;
        if theirs {
            let mut r = request.clone();
            r["remote"] = json!(true);
            self.inner.post(&r);
        } else {
            self.inner.post(request);
        }
    }
    fn wait(&self) -> Incoming {
        if *self.remote.lock().unwrap() {
            let ev = self.net.recv().unwrap_or_else(|| panic!("the other player has left the game"));
            return if let Some(a) = ev.get("answer") {
                Incoming::Answer(a.clone())
            } else if let Some(q) = ev.get("query") {
                Incoming::Query(q.clone())
            } else {
                panic!("the other player sent something that is not an answer or a query: {}", ev)
            };
        }
        let got = self.inner.wait();
        match &got {
            Incoming::Answer(a) => self.net.send(json!({"answer": a})),
            // the page's own look at the record changes nothing: it stays on this machine (as in `RecordingLink`)
            Incoming::Query(q) if q["q"] == "history" || q["q"] == "los_from" || q["q"] == "phys_look" || q["q"] == "entry_look" || q["q"] == "takeover" => {}
            Incoming::Query(q) => self.net.send(json!({"query": q})),
        }
        got
    }
    fn reply(&self, reply: Value) {
        // the other player's queries are run here to keep the battle the same; nobody here asked, so nobody is answered
        if !*self.remote.lock().unwrap() {
            self.inner.reply(reply);
        }
    }
    fn live(&self) -> bool {
        self.inner.live()
    }
    fn take_reseed(&self) -> Option<u64> {
        self.inner.take_reseed()
    }
}
